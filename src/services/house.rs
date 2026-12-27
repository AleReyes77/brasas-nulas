//! La casa trabajando: junta base de datos, caché, avisos en vivo, pagos y correo.

use std::{sync::Arc, time::Duration};

use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

use super::{
    cache::Cache,
    live::Live,
    mail,
    payments::{Gateway, HOLD_SECONDS, Notice},
};
use crate::{
    config::Config,
    domain::{
        booking::{PaymentChoice, Request},
        calendar::{self, clock, parse_clock},
        pricing::{Coupon, Line, Quote, Season, quote, season_on},
    },
    store::{Burger, Experience, NewReservation, PaymentStep, Reservation, Store, StoreError, User, Zone},
};

/// El cupo depende de la hora: se guarda poco tiempo aunque nadie reserve.
const FRESH: Duration = Duration::from_secs(20);

#[derive(Clone)]
pub struct House {
    pub config: Arc<Config>,
    pub store: Store,
    pub cache: Cache,
    pub live: Live,
    pub gateway: Option<Gateway>,
}

#[derive(Debug, thiserror::Error)]
pub enum BookingError {
    #[error("{0}")]
    Refused(&'static str),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("la pasarela falló: {0}")]
    Gateway(anyhow::Error),
}

/// Una hamburguesa con el precio y las que quedan para una fecha.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Offered {
    pub slug: String,
    pub name: String,
    pub price_cents: i64,
    pub base_cents: i64,
    pub left: i64,
    pub stock: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayState {
    Abierto,
    Completo,
    Cerrado,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Day {
    pub date: Date,
    pub state: DayState,
    /// Cambio de precio ese día, en porcentaje.
    pub percent: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slot {
    pub time: String,
    pub zones: Vec<Free>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Free {
    pub slug: String,
    pub left: i64,
}

/// Reserva hecha y, si se paga en línea, dónde pagar.
pub struct Booked {
    pub reservation: Reservation,
    pub checkout: Option<String>,
}

struct Priced {
    experience: Experience,
    burgers: Vec<(Burger, i64, i64)>,
    coupon: Option<Coupon>,
    quote: Quote,
}

impl House {
    pub fn today() -> Date {
        calendar::now().date()
    }

    /// La carta de hamburguesas para una fecha, con precio de temporada.
    pub async fn offered(&self, date: Date) -> Result<Vec<Offered>, StoreError> {
        let key = format!("carta:{date}");
        if let Some(saved) = self.cache.get(&key).await {
            return Ok(saved);
        }
        let (burgers, taken, seasons) =
            tokio::try_join!(self.store.burgers(), self.store.set_aside(date), self.store.seasons())?;
        let season = season_on(&seasons, date);
        let list: Vec<_> = burgers
            .into_iter()
            .map(|burger| Offered {
                price_cents: season.map_or(burger.price_cents, |season| season.adjust(burger.price_cents)),
                base_cents: burger.price_cents,
                left: (burger.daily_stock - taken.get(&burger.id).copied().unwrap_or(0)).max(0),
                stock: burger.daily_stock,
                slug: burger.slug,
                name: burger.name,
            })
            .collect();
        self.cache.set(&key, &list, FRESH).await;
        Ok(list)
    }

    /// Los días que se pueden elegir y cómo están.
    pub async fn calendar(&self, experience: &str, party: i64) -> Result<Vec<Day>, StoreError> {
        let key = format!("mes:{experience}:{party}");
        if let Some(saved) = self.cache.get(&key).await {
            return Ok(saved);
        }
        let now = calendar::now();
        let today = now.date();
        let last = calendar::last_day(today).unwrap_or(today);
        let experience = self.store.experience(experience).await?;
        let (zones, closed, seasons, busy) = tokio::try_join!(
            self.places(&experience),
            self.store.closures(),
            self.store.seasons(),
            self.store.busy(today, last)
        )?;
        let days: Vec<_> = today
            .series(1.day())
            .take_while(|date| *date <= last)
            .map(|date| {
                let starts = if closed.contains(&date) { Vec::new() } else { starts(&experience, date, &now) };
                let free = starts.iter().any(|start| {
                    zones.iter().any(|zone| {
                        let taken = busy
                            .get(&(date, zone.id))
                            .map_or(0, |busy| calendar::peak(busy, *start, start + experience.minutes));
                        zone.seats - taken >= party
                    })
                });
                let state = match (starts.is_empty(), free) {
                    (true, _) => DayState::Cerrado,
                    (false, true) => DayState::Abierto,
                    (false, false) => DayState::Completo,
                };
                Day { date, state, percent: season_on(&seasons, date).map_or(0, |season| season.percent) }
            })
            .collect();
        self.cache.set(&key, &days, FRESH).await;
        Ok(days)
    }

    /// Horas de un día y lugares libres en cada zona.
    pub async fn hours(&self, experience: &str, date: Date, party: i64) -> Result<Vec<Slot>, StoreError> {
        let key = format!("cupo:{date}:{experience}:{party}");
        if let Some(saved) = self.cache.get(&key).await {
            return Ok(saved);
        }
        let now = calendar::now();
        let experience = self.store.experience(experience).await?;
        let (zones, closed, busy) =
            tokio::try_join!(self.places(&experience), self.store.closures(), self.store.busy(date, date))?;
        let bookable = calendar::is_bookable(date, now.date()) && !closed.contains(&date);
        let starts = if bookable { starts(&experience, date, &now) } else { Vec::new() };
        let slots: Vec<_> = starts
            .into_iter()
            .map(|start| Slot {
                time: clock(start),
                zones: zones
                    .iter()
                    .map(|zone| {
                        let taken = busy
                            .get(&(date, zone.id))
                            .map_or(0, |busy| calendar::peak(busy, start, start + experience.minutes));
                        Free { slug: zone.slug.clone(), left: (zone.seats - taken).max(0) }
                    })
                    .filter(|free| free.left >= party)
                    .collect(),
            })
            .collect();
        self.cache.set(&key, &slots, FRESH).await;
        Ok(slots)
    }

    /// Dónde puede ocurrir una experiencia.
    async fn places(&self, experience: &Experience) -> Result<Vec<Zone>, StoreError> {
        let zones = self.store.zones().await?;
        Ok(zones.into_iter().filter(|zone| experience.happens_in(zone)).collect())
    }

    /// Cuánto costaría lo que se está armando en el formulario.
    pub async fn quote(
        &self,
        experience: &str,
        date: Date,
        party: i64,
        items: &[(String, i64)],
        coupon: &str,
    ) -> Result<Quote, StoreError> {
        Ok(self.price(experience, date, party, items, coupon).await?.quote)
    }

    async fn price(
        &self,
        experience: &str,
        date: Date,
        party: i64,
        items: &[(String, i64)],
        coupon: &str,
    ) -> Result<Priced, StoreError> {
        let experience = self.store.experience(experience).await?;
        let seasons = self.store.seasons().await?;
        let season = season_on(&seasons, date);
        let coupon = if coupon.is_empty() { None } else { Some(self.store.coupon(coupon).await?) };
        let mut lines =
            vec![Line { name: experience.name.clone(), quantity: party, unit_cents: experience.price_cents }];
        let mut burgers = Vec::new();
        for (slug, quantity) in items {
            let burger = self.store.burger(slug).await?;
            lines.push(Line { name: burger.name.clone(), quantity: *quantity, unit_cents: burger.price_cents });
            let unit = season.map_or(burger.price_cents, |season: &Season| season.adjust(burger.price_cents));
            burgers.push((burger, *quantity, unit));
        }
        let quote = quote(lines, season, coupon.as_ref(), Self::today())?;
        Ok(Priced { experience, burgers, coupon, quote })
    }

    /// Guarda la reserva y, si toca, abre la página de pago.
    pub async fn book(&self, request: &Request, user: Option<&User>) -> Result<Booked, BookingError> {
        let now = calendar::now();
        let items: Vec<_> = request.items.iter().map(|item| (item.burger.clone(), item.quantity)).collect();
        let priced = self.price(&request.experience, request.date, request.party, &items, &request.coupon).await?;
        let experience = &priced.experience;
        let zone = self.store.zone(&request.zone).await?;
        let start = parse_clock(&request.time).ok_or(BookingError::Refused("Elige una hora de la lista."))?;
        if !(experience.min_party..=experience.max_party).contains(&request.party) {
            return Err(BookingError::Refused("Esa experiencia no admite ese número de personas."));
        }
        if !experience.happens_in(&zone) {
            return Err(BookingError::Refused("Esa experiencia ocurre en otra parte de la casa."));
        }
        if !calendar::is_bookable(request.date, now.date()) || !starts(experience, request.date, &now).contains(&start)
        {
            return Err(BookingError::Refused("Esa hora ya no está disponible. Elige otra."));
        }
        let online = request.payment == PaymentChoice::EnLinea && priced.quote.total_cents > 0;
        let gateway = self.gateway.as_ref().filter(|_| online);
        if online && gateway.is_none() {
            return Err(BookingError::Refused("Por ahora el pago se hace en la casa."));
        }
        let reservation = self
            .store
            .reserve(&NewReservation {
                user_id: user.map(|user| user.id),
                name: &request.name,
                email: &request.email,
                phone: &request.phone,
                notes: &request.notes,
                date: request.date,
                start,
                end: start + experience.minutes,
                party: request.party,
                zone_id: zone.id,
                seats: zone.seats,
                experience_id: experience.id,
                items: priced.burgers.iter().map(|(burger, quantity, unit)| (burger, *quantity, *unit)).collect(),
                quote: &priced.quote,
                coupon: priced.coupon.as_ref(),
                hold: gateway.map(|_| HOLD_SECONDS),
            })
            .await?;
        self.changed(reservation.date).await;
        let Some(gateway) = gateway else {
            self.write_to_guest(&reservation, false).await;
            return Ok(Booked { reservation, checkout: None });
        };
        match gateway.checkout(&reservation, &self.config.base_url).await {
            Ok(url) => Ok(Booked { reservation, checkout: Some(url) }),
            Err(error) => {
                // Sin página de pago, retener la mesa no sirve de nada.
                self.store.set_status(&reservation.code, "cancelada").await?;
                self.changed(reservation.date).await;
                Err(BookingError::Gateway(error))
            }
        }
    }

    /// Cancela una reserva. Si se pagó y todavía es a tiempo, devuelve el dinero.
    pub async fn cancel(&self, code: &str, by_house: bool) -> Result<Reservation, StoreError> {
        let before = self.store.reservation(code).await?;
        let mut reservation = self.store.set_status(code, "cancelada").await?;
        let in_time = by_house || calendar::free_cancel(before.date, before.start, &calendar::now());
        if reservation.payment == "pagado" && in_time {
            reservation = self.give_back(&reservation).await?;
        }
        self.changed(reservation.date).await;
        self.write_to_guest(&reservation, true).await;
        Ok(reservation)
    }

    /// Devuelve el pago completo. Si la pasarela falla, queda anotado en el panel.
    async fn give_back(&self, reservation: &Reservation) -> Result<Reservation, StoreError> {
        let refunded = match &self.gateway {
            Some(gateway) => gateway.refund(reservation).await,
            None => Err(anyhow::anyhow!("no hay pasarela configurada")),
        };
        let payment = match refunded {
            Ok(()) => "reembolsado",
            Err(error) => {
                tracing::error!(
                    error = format!("{error:#}"),
                    "no se pudo devolver un pago; queda pendiente en el panel"
                );
                "reembolso"
            }
        };
        self.store.set_payment(&reservation.code, payment, &reservation.payment_ref).await?;
        self.store.reservation(&reservation.code).await
    }

    /// Un aviso comprobado de la pasarela.
    pub async fn settle(&self, notice: &Notice) -> Result<(), StoreError> {
        match self.store.payment_event(&notice.event, &notice.code, &notice.step).await {
            Ok(Some(reservation)) => {
                self.changed(reservation.date).await;
                match (&notice.step, reservation.status.as_str()) {
                    (PaymentStep::Paid { .. }, "confirmada") => self.write_to_guest(&reservation, false).await,
                    // Pagó cuando la mesa ya se había soltado: se le devuelve.
                    (PaymentStep::Paid { .. }, "cancelada") => {
                        self.give_back(&reservation).await?;
                    }
                    _ => {}
                }
                Ok(())
            }
            // Repetido, o de una reserva que ya no existe: no hay nada que hacer.
            Ok(None) | Err(StoreError::NotFound) => Ok(()),
            Err(error) => Err(error),
        }
    }

    async fn write_to_guest(&self, reservation: &Reservation, cancelled: bool) {
        if self.config.smtp_url.is_none() || reservation.email.is_empty() {
            return;
        }
        let queued = async {
            let (subject, body) = if cancelled {
                mail::cancellation(reservation)
            } else {
                mail::confirmation(reservation, &self.store.items(reservation.id).await?, &self.config.base_url)
            };
            self.store.queue_letter(&reservation.email, &subject, &body).await
        };
        if let Err(error) = queued.await {
            tracing::error!(%error, "no se pudo preparar un correo");
        }
    }

    /// Olvida lo guardado de un día y avisa a quienes están mirando.
    pub async fn changed(&self, date: Date) {
        self.cache.forget(&format!("cupo:{date}")).await;
        self.cache.forget(&format!("carta:{date}")).await;
        self.cache.forget("mes:").await;
        self.live.announce(date).await;
    }

    /// Algo cambió desde el panel: todo lo guardado puede ser viejo.
    pub async fn changed_everything(&self) {
        self.cache.forget("").await;
        self.live.announce(Self::today()).await;
    }

    /// Suelta las mesas que nadie terminó de pagar.
    pub async fn release_forever(self) {
        let mut pause = tokio::time::interval(Duration::from_secs(30));
        loop {
            pause.tick().await;
            match self.store.release_expired().await {
                Ok(dates) => {
                    for date in dates {
                        self.changed(date).await;
                    }
                }
                Err(error) => tracing::error!(%error, "no se pudieron revisar las reservas sin pagar"),
            }
        }
    }
}

/// Horas de inicio de una experiencia en una fecha.
fn starts(experience: &Experience, date: Date, now: &Zoned) -> Vec<i64> {
    if !calendar::on_weekday(&experience.weekdays, date) {
        return Vec::new();
    }
    calendar::starts(date, experience.minutes, experience.from_min, experience.to_min, now)
}
