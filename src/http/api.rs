//! API en JSON que usan el formulario de reservas y la carta en vivo.

use std::{convert::Infallible, time::Duration};

use axum::{
    Json,
    extract::{
        Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{HeaderMap, StatusCode},
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::{Stream, StreamExt};
use jiff::civil::Date;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio_stream::wrappers::BroadcastStream;

use super::{AppState, error::AppError, session::SignedIn};
use crate::{
    domain::{
        booking::{Item, Request},
        calendar,
    },
    services::house::{Day, House, Offered, Slot},
};

/// La mesa más grande que se reserva desde el sitio.
const MAX_PARTY: i64 = 8;

type Asked<T> = Result<Query<T>, QueryRejection>;
type Sent<T> = Result<Json<T>, JsonRejection>;

#[derive(Deserialize)]
pub struct OnDate {
    date: Option<Date>,
}

pub async fn burgers(State(state): State<AppState>, query: Asked<OnDate>) -> Result<Json<Vec<Offered>>, AppError> {
    let date = query?.date.unwrap_or_else(House::today);
    // Solo se guardan en caché fechas que se pueden reservar.
    if !calendar::is_bookable(date, House::today()) {
        return Err(AppError::Invalid("Esa fecha todavía no se puede reservar.".into()));
    }
    Ok(Json(state.house.offered(date).await?))
}

#[derive(Deserialize)]
pub struct ForParty {
    experience: String,
    party: i64,
}

impl ForParty {
    fn check(&self) -> Result<(), AppError> {
        if (1..=MAX_PARTY).contains(&self.party) {
            Ok(())
        } else {
            Err(AppError::Invalid(format!("Desde aquí se reserva para entre 1 y {MAX_PARTY} personas.")))
        }
    }
}

pub async fn calendar(State(state): State<AppState>, query: Asked<ForParty>) -> Result<Json<Vec<Day>>, AppError> {
    let Query(asked) = query?;
    asked.check()?;
    Ok(Json(state.house.calendar(&asked.experience, asked.party).await?))
}

#[derive(Deserialize)]
pub struct ForDay {
    date: Date,
    experience: String,
    party: i64,
}

pub async fn hours(State(state): State<AppState>, query: Asked<ForDay>) -> Result<Json<Vec<Slot>>, AppError> {
    let Query(ForDay { date, experience, party }) = query?;
    let asked = ForParty { experience, party };
    asked.check()?;
    if !calendar::is_bookable(date, House::today()) {
        return Ok(Json(Vec::new()));
    }
    Ok(Json(state.house.hours(&asked.experience, date, party).await?))
}

#[derive(Deserialize)]
pub struct ToQuote {
    date: Date,
    party: i64,
    experience: String,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    coupon: String,
}

pub async fn quote(State(state): State<AppState>, body: Sent<ToQuote>) -> Result<Json<Value>, AppError> {
    let Json(asked) = body?;
    ForParty { experience: String::new(), party: asked.party }.check()?;
    let items: Vec<_> = asked
        .items
        .into_iter()
        .filter(|item| (1..=99).contains(&item.quantity))
        .take(20)
        .map(|item| (item.burger, item.quantity))
        .collect();
    let coupon = asked.coupon.trim();
    let quote = state.house.quote(&asked.experience, asked.date, asked.party, &items, coupon).await?;
    Ok(Json(json!(quote)))
}

pub async fn book(
    State(state): State<AppState>,
    person: Option<SignedIn>,
    body: Sent<Request>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let Json(request) = body?;
    if !request.website.is_empty() {
        // Un programa llenó el campo escondido: se le responde como si nada.
        return Ok((StatusCode::CREATED, Json(json!({ "code": "", "url": "/" }))));
    }
    let request = request.check()?;
    ForParty { experience: String::new(), party: request.party }.check()?;
    let user = person.map(|person| person.user).filter(|user| !user.is_admin());
    let booked = state.house.book(&request, user.as_ref()).await?;
    let code = booked.reservation.code;
    let page = format!("/reserva/{code}");
    Ok((StatusCode::CREATED, Json(json!({ "code": code, "url": page, "checkout": booked.checkout }))))
}

/// Avisa a quien está mirando cuando cambia el cupo de un día.
pub async fn live(State(state): State<AppState>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let changes = BroadcastStream::new(state.house.live.listen()).map(|message| {
        // Si se perdió algún aviso, el navegador vuelve a preguntar por todo.
        Ok(Event::default().event("cupo").data(message.unwrap_or_else(|_| "todo".into())))
    });
    Sse::new(changes).keep_alive(KeepAlive::new().interval(Duration::from_secs(20)))
}

/// Avisos firmados de la pasarela de pago.
pub async fn payment_notice(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Result<StatusCode, AppError> {
    let Some(gateway) = &state.house.gateway else { return Err(AppError::NotFound) };
    let signature = headers.get("stripe-signature").and_then(|value| value.to_str().ok()).unwrap_or_default();
    let notice = gateway.read_notice(signature, &body, jiff::Timestamp::now().as_second()).map_err(|error| {
        tracing::warn!(%error, "aviso de pago rechazado");
        AppError::Invalid("Aviso no válido.".into())
    })?;
    if let Some(notice) = notice {
        state.house.settle(&notice).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
