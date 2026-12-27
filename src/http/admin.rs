//! El panel del equipo: el día, la carta, los precios, la galería y los clientes.

use std::collections::HashMap;

use askama::Template;
use axum::{
    Form,
    extract::{Multipart, Path, Query, State},
    response::{Html, Redirect},
};
use jiff::{ToSpan, civil::Date};
use serde::Deserialize;

use super::{
    AppState,
    error::{AppError, PageError},
    session::Admin,
    uploads,
    view::filters,
};
use crate::{
    domain::{Rejection, tidy},
    services::house::House,
    store::{
        Customer, DayTotals, Media, Reservation, ReservedItem,
        resources::{self, Field, Kind, RESOURCES, Resource, Values},
    },
};

type Page = Result<Html<String>, PageError>;
type Done = Result<Redirect, PageError>;

/// Lo que necesita `admin/base.html`.
struct Frame {
    css: String,
    js: String,
    /// Dónde está la persona, para marcarlo en el menú.
    place: String,
    tables: &'static [Resource],
}

impl Frame {
    fn new(state: &AppState, place: &str) -> Self {
        Self {
            css: state.assets.url("app.css"),
            js: state.assets.url("app.js"),
            place: place.to_owned(),
            tables: RESOURCES,
        }
    }
}

/// Una reserva con lo que dejó apartado.
struct Table {
    reservation: Reservation,
    items: Vec<ReservedItem>,
}

async fn with_items(state: &AppState, reservations: Vec<Reservation>) -> Result<Vec<Table>, AppError> {
    let mut tables = Vec::with_capacity(reservations.len());
    for reservation in reservations {
        let items = state.house.store.items(reservation.id).await?;
        tables.push(Table { reservation, items });
    }
    Ok(tables)
}

#[derive(Template)]
#[template(path = "admin/day.html")]
struct Day {
    frame: Frame,
    date: Date,
    today: Date,
    before: Date,
    after: Date,
    totals: DayTotals,
    tables: Vec<Table>,
    burgers: Vec<crate::services::house::Offered>,
    /// Pagos que hay que devolver a mano.
    gateway: bool,
}

#[derive(Deserialize, Default)]
pub struct OnDate {
    fecha: Option<Date>,
}

pub async fn day(State(state): State<AppState>, _: Admin, Query(asked): Query<OnDate>) -> Page {
    let today = House::today();
    let date = asked.fecha.unwrap_or(today);
    let store = &state.house.store;
    let (reservations, totals) = tokio::try_join!(store.reservations_on(date), store.day_totals(date))?;
    let page = Day {
        frame: Frame::new(&state, "dia"),
        date,
        today,
        before: date.saturating_sub(1.day()),
        after: date.saturating_add(1.day()),
        totals,
        tables: with_items(&state, reservations).await?,
        burgers: state.house.offered(date).await?,
        gateway: state.house.gateway.is_some(),
    };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "admin/search.html")]
struct Search {
    frame: Frame,
    text: String,
    tables: Vec<Table>,
    customers: Vec<Customer>,
    erased: Option<u64>,
}

#[derive(Deserialize, Default)]
pub struct Asked {
    #[serde(default)]
    q: String,
    borradas: Option<u64>,
}

pub async fn search(State(state): State<AppState>, _: Admin, Query(asked): Query<Asked>) -> Page {
    let text = tidy(&asked.q);
    let store = &state.house.store;
    let reservations = if text.is_empty() { Vec::new() } else { store.search_reservations(&text).await? };
    let page = Search {
        frame: Frame::new(&state, "clientes"),
        customers: store.customers(&text).await?,
        tables: with_items(&state, reservations).await?,
        erased: asked.borradas,
        text,
    };
    Ok(Html(page.render()?))
}

#[derive(Deserialize)]
pub struct Person {
    email: String,
}

pub async fn erase_customer(State(state): State<AppState>, _: Admin, Form(person): Form<Person>) -> Done {
    let erased = state.house.store.erase_customer(person.email.trim(), House::today()).await?;
    Ok(Redirect::to(&format!("/admin/buscar?borradas={erased}")))
}

#[derive(Deserialize)]
pub struct NewStatus {
    status: String,
}

pub async fn set_status(
    State(state): State<AppState>,
    _: Admin,
    Path(code): Path<String>,
    Form(new): Form<NewStatus>,
) -> Done {
    let reservation = if new.status == "cancelada" {
        state.house.cancel(&code, true).await?
    } else {
        let reservation = state.house.store.set_status(&code, &new.status).await?;
        state.house.changed(reservation.date).await;
        reservation
    };
    Ok(Redirect::to(&format!("/admin?fecha={}", reservation.date)))
}

fn find(table: &str) -> Result<&'static Resource, AppError> {
    resources::find(table).ok_or(AppError::NotFound)
}

#[derive(Template)]
#[template(path = "admin/table.html")]
struct List {
    frame: Frame,
    resource: &'static Resource,
    rows: Vec<(i64, Values)>,
    saved: bool,
}

impl List {
    /// Una celda, escrita para leer y no para editar.
    fn cell(&self, row: &Values, name: &str) -> String {
        let value = row.get(name).map_or("", String::as_str);
        match self.resource.kind(name) {
            Kind::Flag => if value == "1" { "Sí" } else { "No" }.into(),
            Kind::Money => format!("${value}"),
            Kind::Weekdays => filters::dias(value, &()).unwrap_or_default(),
            _ if name == "percent" => format!("{value} %"),
            _ if value.chars().count() > 90 => value.chars().take(88).chain("…".chars()).collect(),
            _ => value.to_owned(),
        }
    }
}

#[derive(Deserialize, Default)]
pub struct Saved {
    #[serde(default)]
    guardado: String,
}

pub async fn table(
    State(state): State<AppState>,
    _: Admin,
    Path(table): Path<String>,
    Query(saved): Query<Saved>,
) -> Page {
    let resource = find(&table)?;
    let rows = state.house.store.rows(resource).await?;
    let page = List { frame: Frame::new(&state, resource.table), resource, rows, saved: !saved.guardado.is_empty() };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "admin/row.html")]
struct Edit {
    frame: Frame,
    resource: &'static Resource,
    /// `None` mientras se crea.
    id: Option<i64>,
    values: Values,
    errors: HashMap<&'static str, String>,
}

impl Edit {
    fn value(&self, field: &Field) -> &str {
        self.values.get(field.name).map_or("", String::as_str)
    }

    fn error(&self, field: &Field) -> &str {
        self.errors.get(field.name).map_or("", String::as_str)
    }

    /// Qué control de formulario corresponde a cada dato.
    fn input(field: &Field) -> &'static str {
        match field.kind {
            Kind::Whole => "number",
            Kind::Date => "date",
            _ => "text",
        }
    }
}

/// `nueva` para crear; un número para corregir.
fn parse_id(id: &str) -> Result<Option<i64>, AppError> {
    if id == "nueva" { Ok(None) } else { id.parse().map(Some).map_err(|_| AppError::NotFound) }
}

pub async fn row(State(state): State<AppState>, _: Admin, Path((table, id)): Path<(String, String)>) -> Page {
    let resource = find(&table)?;
    let id = parse_id(&id)?;
    let values = match id {
        Some(id) => state.house.store.row(resource, id).await?,
        None if resource.can_add => {
            Values::from([("visible".into(), "1".into()), ("weekdays".into(), "234567".into())])
        }
        None => return Err(AppError::NotFound.into()),
    };
    let page = Edit { frame: Frame::new(&state, resource.table), resource, id, values, errors: HashMap::new() };
    Ok(Html(page.render()?))
}

pub async fn save(
    State(state): State<AppState>,
    _: Admin,
    Path((table, id)): Path<(String, String)>,
    Form(values): Form<Values>,
) -> Result<Result<Redirect, Html<String>>, PageError> {
    let resource = find(&table)?;
    let id = parse_id(&id)?;
    if id.is_none() && !resource.can_add {
        return Err(AppError::NotFound.into());
    }
    match state.house.store.save_row(resource, id, &values).await? {
        Ok(()) => {
            state.house.changed_everything().await;
            Ok(Ok(Redirect::to(&format!("/admin/tablas/{table}?guardado=1"))))
        }
        Err(Rejection(problems)) => {
            let errors = problems.into_iter().map(|problem| (problem.field, problem.message)).collect();
            let page = Edit { frame: Frame::new(&state, resource.table), resource, id, values, errors };
            Ok(Err(Html(page.render()?)))
        }
    }
}

pub async fn delete(State(state): State<AppState>, _: Admin, Path((table, id)): Path<(String, i64)>) -> Done {
    state.house.store.delete_row(find(&table)?, id).await?;
    state.house.changed_everything().await;
    Ok(Redirect::to(&format!("/admin/tablas/{table}?guardado=1")))
}

#[derive(Template)]
#[template(path = "admin/gallery.html")]
struct Gallery {
    frame: Frame,
    media: Vec<Media>,
}

pub async fn gallery(State(state): State<AppState>, _: Admin) -> Page {
    let page = Gallery { frame: Frame::new(&state, "galeria"), media: state.house.store.gallery(true).await? };
    Ok(Html(page.render()?))
}

#[derive(Default)]
struct Upload {
    file: Option<(&'static str, String)>,
    alt: String,
    width: i64,
    height: i64,
}

pub async fn upload(State(state): State<AppState>, _: Admin, form: Multipart) -> Done {
    let folder = &state.house.config.uploads;
    let mut upload = Upload::default();
    let result = receive(form, &state, &mut upload).await;
    match (result, upload.file) {
        (Ok(()), Some((kind, name))) if !upload.alt.is_empty() => {
            state.house.store.add_media(kind, &name, &upload.alt, (upload.width, upload.height)).await?;
            Ok(Redirect::to("/admin/galeria"))
        }
        (result, file) => {
            // Un archivo sin su ficha no se vería nunca: no se deja en el disco.
            if let Some((_, name)) = file {
                uploads::discard(folder, &name).await;
            }
            result?;
            Err(AppError::Invalid("Elige un archivo y describe lo que se ve en él.".into()).into())
        }
    }
}

async fn receive(mut form: Multipart, state: &AppState, upload: &mut Upload) -> Result<(), AppError> {
    let broken = |_| AppError::Invalid("El formulario no llegó completo.".into());
    while let Some(field) = form.next_field().await.map_err(broken)? {
        match field.name().unwrap_or_default() {
            "file" if upload.file.is_none() => {
                upload.file = Some(uploads::save(field, &state.house.config.uploads).await?);
            }
            "alt" => upload.alt = tidy(&field.text().await.map_err(broken)?).chars().take(160).collect(),
            name @ ("width" | "height") => {
                let side = if name == "width" { &mut upload.width } else { &mut upload.height };
                // Solo sirve para reservar el espacio: si no llega, se supone 4:3.
                let fallback = if name == "width" { 4 } else { 3 };
                *side = field
                    .text()
                    .await
                    .map_err(broken)?
                    .parse()
                    .ok()
                    .filter(|side| (1..=20_000).contains(side))
                    .unwrap_or(fallback);
            }
            _ => {}
        }
    }
    if upload.width == 0 || upload.height == 0 {
        (upload.width, upload.height) = (4, 3);
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct Shown {
    visible: bool,
}

pub async fn show_media(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<i64>,
    Form(shown): Form<Shown>,
) -> Done {
    state.house.store.show_media(id, shown.visible).await?;
    Ok(Redirect::to("/admin/galeria"))
}

pub async fn delete_media(State(state): State<AppState>, _: Admin, Path(id): Path<i64>) -> Done {
    if let Some(file) = state.house.store.remove_media(id).await? {
        uploads::discard(&state.house.config.uploads, &file).await;
    }
    Ok(Redirect::to("/admin/galeria"))
}
