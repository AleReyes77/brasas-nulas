//! Las páginas del sitio.

use askama::Template;
use axum::{
    Form,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use super::{
    AppState,
    error::{AppError, PageError},
    ics,
    seo::{self, FAQ},
    session::SignedIn,
    view::{ADDRESS, Shell, filters},
};
use crate::{
    domain::{
        calendar::{self, FREE_CANCEL_HOURS},
        pricing::{Season, season_on},
        tidy,
    },
    services::house::{House, Offered},
    store::{Burger, Dish, Experience, Media, Offer, Reservation, ReservedItem, Review, StoreError, User, Zone},
};

type Page = Result<Html<String>, PageError>;

/// Una hamburguesa con su precio y las que quedan hoy.
struct Plate {
    burger: Burger,
    today: Offered,
}

/// Las secciones de la carta, en el orden en que se leen.
const SECTIONS: [(&str, &str); 4] =
    [("entradas", "Para abrir"), ("guarniciones", "Al lado"), ("postres", "Para cerrar"), ("bebidas", "Para beber")];

struct Section {
    title: &'static str,
    dishes: Vec<Dish>,
}

async fn plates(state: &AppState) -> Result<Vec<Plate>, AppError> {
    let (burgers, today) = tokio::try_join!(state.house.store.burgers(), state.house.offered(House::today()))?;
    let pair = |burger: Burger| {
        today.iter().find(|offered| offered.slug == burger.slug).cloned().map(|today| Plate { burger, today })
    };
    Ok(burgers.into_iter().filter_map(pair).collect())
}

async fn sections(state: &AppState) -> Result<Vec<Section>, AppError> {
    let mut dishes = state.house.store.dishes().await?;
    let sections = SECTIONS
        .map(|(key, title)| Section { title, dishes: dishes.extract_if(.., |dish| dish.section == key).collect() });
    Ok(sections.into_iter().filter(|section| !section.dishes.is_empty()).collect())
}

#[derive(Template)]
#[template(path = "home.html")]
struct Home {
    shell: Shell,
    plates: Vec<Plate>,
    sections: Vec<Section>,
    zones: Vec<Zone>,
    experiences: Vec<Experience>,
    seasons: Vec<Season>,
    season: Option<Season>,
    offers: Vec<Offer>,
    reviews: Vec<Review>,
    rating: Option<(f64, i64)>,
    gallery: Vec<Media>,
    faq: &'static [(&'static str, &'static str)],
    address: &'static str,
    pays_online: bool,
    user: Option<User>,
}

pub async fn home(State(state): State<AppState>, person: Option<SignedIn>) -> Page {
    let store = &state.house.store;
    let today = House::today();
    let (plates, sections) = tokio::try_join!(plates(&state), sections(&state))?;
    let (zones, experiences, seasons, offers) =
        tokio::try_join!(store.zones(), store.experiences(), store.seasons(), store.offers(today))?;
    let (reviews, rating, gallery) = tokio::try_join!(store.reviews(), store.rating(), store.gallery(false))?;
    let shell = Shell::new(
        &state,
        "portada",
        "/",
        "Brasas Nulas | Hamburguesas a la brasa en Managua",
        "Hamburguesas de lujo a la brasa en Managua: pan horneado hoy, carne madurada y nueve capas hechas en casa. Mira la carta y reserva tu mesa.",
    );
    let structured = seo::home(&state.house.config.base_url, &shell, rating);
    let page = Home {
        shell: shell.describing(&structured),
        plates,
        sections,
        zones,
        experiences,
        season: season_on(&seasons, today).cloned(),
        seasons: seasons.into_iter().filter(|season| season.ends_on >= today).collect(),
        offers,
        reviews,
        rating,
        gallery,
        faq: FAQ,
        address: ADDRESS,
        pays_online: state.house.gateway.is_some(),
        user: person.map(|person| person.user).filter(|user| !user.is_admin()),
    };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "menu.html")]
struct Menu {
    shell: Shell,
    plates: Vec<Plate>,
    sections: Vec<Section>,
    season: Option<Season>,
}

pub async fn menu(State(state): State<AppState>) -> Page {
    let (plates, sections) = tokio::try_join!(plates(&state), sections(&state))?;
    let seasons = state.house.store.seasons().await?;
    let shell = Shell::new(
        &state,
        "carta",
        "/carta",
        "Carta y precios de hoy | Brasas Nulas, Managua",
        "La carta completa de Brasas Nulas con precios de hoy: hamburguesas a la brasa, entradas, papas de doble fritura, postres y bebidas en Managua.",
    );
    let lists: Vec<_> = sections.iter().map(|section| (section.title, section.dishes.as_slice())).collect();
    let burgers: Vec<_> = plates.iter().map(|plate| (&plate.burger, plate.today.price_cents)).collect();
    let structured = seo::menu(&state.house.config.base_url, &burgers, &lists);
    let page = Menu {
        shell: shell.describing(&structured),
        plates,
        sections,
        season: season_on(&seasons, House::today()).cloned(),
    };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "burger.html")]
struct BurgerPage {
    shell: Shell,
    plate: Plate,
    others: Vec<Plate>,
}

pub async fn burger(State(state): State<AppState>, Path(slug): Path<String>) -> Page {
    let mut others = plates(&state).await?;
    let position = others.iter().position(|plate| plate.burger.slug == slug).ok_or(AppError::NotFound)?;
    let plate = others.remove(position);
    let Burger { name, tagline, description, image, .. } = &plate.burger;
    let summary: String = description.split_inclusive('.').next().unwrap_or(description).into();
    let mut shell = Shell::new(
        &state,
        "hamburguesa",
        &format!("/hamburguesas/{slug}"),
        &format!("{name}: hamburguesa a la brasa en Managua | Brasas Nulas"),
        &format!("{tagline} {summary} Reserva y aparta la tuya en Brasas Nulas, Managua."),
    );
    shell.image = format!("{}/static/img/{image}-1600.webp", state.house.config.base_url);
    let structured = seo::burger(&state.house.config.base_url, &shell, &plate.burger, plate.today.price_cents);
    Ok(Html(BurgerPage { shell: shell.describing(&structured), plate, others }.render()?))
}

#[derive(Template)]
#[template(path = "privacy.html")]
struct Privacy {
    shell: Shell,
}

pub async fn privacy(State(state): State<AppState>) -> Page {
    let description =
        "Qué datos guarda Brasas Nulas cuando reservas o abres una cuenta, para qué los usa y cómo borrarlos.";
    let shell = Shell::new(&state, "texto", "/privacidad", "Privacidad | Brasas Nulas", description);
    Ok(Html(Privacy { shell }.render()?))
}

#[derive(Template)]
#[template(path = "account.html")]
struct Account {
    shell: Shell,
    user: Option<User>,
    reservations: Vec<Reservation>,
    for_team: bool,
}

#[derive(Deserialize, Default)]
pub struct Back {
    #[serde(default)]
    volver: String,
}

pub async fn account(
    State(state): State<AppState>,
    person: Option<SignedIn>,
    Query(back): Query<Back>,
) -> Result<Response, PageError> {
    let user = person.map(|person| person.user);
    if user.as_ref().is_some_and(User::is_admin) {
        return Ok(Redirect::to("/admin").into_response());
    }
    let reservations = match &user {
        Some(user) => state.house.store.reservations_of(user.id).await?,
        None => Vec::new(),
    };
    let shell =
        Shell::new(&state, "cuenta", "/cuenta", "Tu cuenta | Brasas Nulas", "Tus reservas y tus datos.").private();
    let page = Account { shell, user, reservations, for_team: back.volver == "panel" };
    Ok(Html(page.render()?).into_response())
}

#[derive(Template)]
#[template(path = "reservation.html")]
#[allow(clippy::struct_excessive_bools)] // Son preguntas independientes de la plantilla.
struct Booking {
    shell: Shell,
    reservation: Reservation,
    items: Vec<ReservedItem>,
    /// Lo que cuesta la experiencia, sin las hamburguesas apartadas.
    experience_cents: i64,
    address: &'static str,
    /// La pasarela mandó de vuelta a esta persona, pero su aviso aún no llega.
    just_paid: bool,
    is_free_to_cancel: bool,
    cancel_hours: i64,
    can_review: bool,
    reviewed: bool,
}

#[derive(Deserialize, Default)]
pub struct Arrival {
    #[serde(default)]
    pago: String,
    #[serde(default)]
    opinion: String,
}

/// Quien ya vino puede contar cómo le fue.
async fn can_review(state: &AppState, reservation: &Reservation) -> Result<bool, StoreError> {
    let came = match reservation.status.as_str() {
        "sentada" | "completada" => true,
        "confirmada" => reservation.date < House::today(),
        _ => false,
    };
    Ok(came && !state.house.store.has_review(reservation.id).await?)
}

pub async fn reservation(
    State(state): State<AppState>,
    Path(code): Path<String>,
    Query(arrival): Query<Arrival>,
) -> Page {
    let reservation = state.house.store.reservation(&code).await?;
    let (items, can_review) =
        tokio::try_join!(state.house.store.items(reservation.id), can_review(&state, &reservation))?;
    let shell =
        Shell::new(&state, "reserva", &format!("/reserva/{code}"), "Tu mesa | Brasas Nulas", "Tu reserva.").private();
    let page = Booking {
        just_paid: arrival.pago == "recibido" && reservation.status == "pendiente",
        reviewed: arrival.opinion == "gracias",
        is_free_to_cancel: calendar::free_cancel(reservation.date, reservation.start, &calendar::now()),
        cancel_hours: FREE_CANCEL_HOURS,
        address: ADDRESS,
        experience_cents: reservation.subtotal_cents
            - items.iter().map(|item| item.quantity * item.unit_cents).sum::<i64>(),
        shell,
        reservation,
        items,
        can_review,
    };
    Ok(Html(page.render()?))
}

pub async fn calendar_file(State(state): State<AppState>, Path(code): Path<String>) -> Result<Response, PageError> {
    let reservation = state.house.store.reservation(&code).await?;
    let file = ics::event(&reservation, ADDRESS, &state.house.config.base_url);
    let headers = [
        (header::CONTENT_TYPE, "text/calendar; charset=utf-8"),
        (header::CONTENT_DISPOSITION, "attachment; filename=\"brasas-nulas.ics\""),
    ];
    Ok((headers, file).into_response())
}

pub async fn cancel(State(state): State<AppState>, Path(code): Path<String>) -> Result<Redirect, PageError> {
    if state.house.store.reservation(&code).await?.can_be_cancelled() {
        state.house.cancel(&code, false).await?;
    }
    Ok(Redirect::to(&format!("/reserva/{code}")))
}

#[derive(Deserialize)]
pub struct Opinion {
    rating: i64,
    body: String,
}

pub async fn review(
    State(state): State<AppState>,
    Path(code): Path<String>,
    Form(opinion): Form<Opinion>,
) -> Result<Redirect, PageError> {
    let reservation = state.house.store.reservation(&code).await?;
    let body = tidy(&opinion.body);
    if !can_review(&state, &reservation).await? {
        return Err(AppError::Conflict.into());
    }
    if !(1..=5).contains(&opinion.rating) || !(10..=600).contains(&body.chars().count()) {
        return Err(AppError::Invalid("Elige una nota y escribe entre 10 y 600 letras.".into()).into());
    }
    let first_name = reservation.name.split(' ').next().unwrap_or_default();
    state.house.store.add_review(reservation.id, first_name, opinion.rating, &body).await?;
    Ok(Redirect::to(&format!("/reserva/{code}?opinion=gracias")))
}

pub async fn robots(State(state): State<AppState>) -> Response {
    let base = &state.house.config.base_url;
    let text = format!(
        "User-agent: *\nDisallow: /admin\nDisallow: /api/\nDisallow: /cuenta\nDisallow: /reserva/\n\nSitemap: {base}/sitemap.xml\n"
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response()
}

pub async fn sitemap(State(state): State<AppState>) -> Result<Response, AppError> {
    let burgers = state.house.store.burgers().await?;
    let xml = seo::sitemap(&state.house.config.base_url, &burgers);
    Ok(([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], xml).into_response())
}

/// Si la casa puede atender: la base responde y, si hay Redis, también.
pub async fn ready(State(state): State<AppState>) -> Response {
    let (store, cache) = tokio::join!(state.house.store.ping(), state.house.cache.ping());
    if let Err(error) = store {
        tracing::error!(%error, "la base de datos no responde");
        return (StatusCode::SERVICE_UNAVAILABLE, "la base de datos no responde").into_response();
    }
    // Sin Redis el sitio sigue: solo pierde la caché y los avisos entre copias.
    (StatusCode::OK, if cache { "ok" } else { "ok, sin caché" }).into_response()
}

pub async fn not_found(uri: axum::http::Uri, headers: axum::http::HeaderMap) -> Response {
    super::error::for_path(uri.path(), &headers, AppError::NotFound)
}
