//! Reservas: cupo, hamburguesas apartadas, pago y vida de cada mesa.

use std::collections::HashMap;

use jiff::civil::Date;
use serde::Serialize;
use sqlx::{FromRow, Row, SqliteConnection, sqlite::SqliteRow};

use super::{MAX_FOUND, Store, StoreError, catalog, like, now, parse_date, random_code};
use crate::domain::{
    calendar::{Busy, peak},
    pricing::{Coupon, Quote},
};

/// Ocupan lugar las confirmadas, las que están en mesa y las que se están pagando.
const ACTIVE: &str =
    "(status IN ('confirmada', 'sentada', 'completada') OR (status = 'pendiente' AND hold_until > unixepoch()))";

const RESERVATION: &str = "SELECT r.id, r.code, r.user_id, r.name, r.email, r.phone, r.date, r.start_min, r.end_min, r.party, \
    r.notes, r.season_name, r.subtotal_cents, r.discount_cents, r.total_cents, r.status, r.payment, r.payment_ref, \
    r.hold_until, r.created_at, z.name AS zone, e.name AS experience, e.slug AS experience_slug, \
    coalesce(c.code, '') AS coupon \
    FROM reservations r JOIN zones z ON z.id = r.zone_id JOIN experiences e ON e.id = r.experience_id \
    LEFT JOIN coupons c ON c.id = r.coupon_id";

#[derive(Debug, Clone, Serialize)]
pub struct Reservation {
    pub id: i64,
    pub code: String,
    pub user_id: Option<i64>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub date: Date,
    pub start: i64,
    pub end: i64,
    pub party: i64,
    pub zone: String,
    pub experience: String,
    pub experience_slug: String,
    pub notes: String,
    pub season: String,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub total_cents: i64,
    pub coupon: String,
    pub status: String,
    pub payment: String,
    pub payment_ref: String,
    pub hold_until: i64,
}

impl Reservation {
    /// Se empezó a pagar y se acabó el tiempo.
    pub fn has_expired(&self) -> bool {
        self.status == "pendiente" && self.hold_until <= now()
    }

    pub fn can_be_cancelled(&self) -> bool {
        matches!(self.status.as_str(), "confirmada" | "pendiente") && !self.has_expired()
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ReservedItem {
    pub name: String,
    pub quantity: i64,
    pub unit_cents: i64,
}

/// Todo lo que se guarda al reservar. El cupo se vuelve a mirar al escribir.
#[derive(Debug)]
pub struct NewReservation<'a> {
    pub user_id: Option<i64>,
    pub name: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
    pub notes: &'a str,
    pub date: Date,
    pub start: i64,
    pub end: i64,
    pub party: i64,
    pub zone_id: i64,
    pub seats: i64,
    pub experience_id: i64,
    /// Hamburguesa, cantidad y precio de temporada.
    pub items: Vec<(&'a super::Burger, i64, i64)>,
    pub quote: &'a Quote,
    pub coupon: Option<&'a Coupon>,
    /// Segundos para terminar de pagar en línea. `None`: queda confirmada.
    pub hold: Option<i64>,
}

/// Lo que pasó con un pago en línea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentStep {
    Paid { reference: String },
    Expired,
}

/// Una persona que ha reservado, con cuenta o sin ella.
#[derive(Debug, Clone, FromRow)]
pub struct Customer {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub visits: i64,
    pub spent_cents: i64,
    pub last_date: String,
    pub has_account: bool,
}

#[derive(Debug, Clone, Default, FromRow)]
pub struct DayTotals {
    pub tables: i64,
    pub people: i64,
    pub cents: i64,
}

impl Store {
    /// Mesas ocupadas entre dos fechas, por día y zona.
    pub async fn busy(&self, from: Date, to: Date) -> Result<HashMap<(Date, i64), Vec<Busy>>, StoreError> {
        let sql = format!(
            "SELECT date, zone_id, start_min, end_min, party FROM reservations WHERE date BETWEEN ? AND ? AND {ACTIVE}"
        );
        let rows = sqlx::query(&sql).bind(from.to_string()).bind(to.to_string()).fetch_all(&self.pool).await?;
        let mut tables: HashMap<_, Vec<Busy>> = HashMap::new();
        for row in rows {
            let place = (parse_date(row.get("date"))?, row.get("zone_id"));
            tables.entry(place).or_default().push((row.get("start_min"), row.get("end_min"), row.get("party")));
        }
        Ok(tables)
    }

    /// Hamburguesas que ya se apartaron para un día.
    pub async fn set_aside(&self, date: Date) -> Result<HashMap<i64, i64>, StoreError> {
        let sql = format!(
            "SELECT burger_id, sum(quantity) FROM reservation_items JOIN reservations ON id = reservation_id \
             WHERE date = ? AND {ACTIVE} GROUP BY burger_id"
        );
        let rows: Vec<(i64, i64)> = sqlx::query_as(&sql).bind(date.to_string()).fetch_all(&self.pool).await?;
        Ok(rows.into_iter().collect())
    }

    /// Guarda la reserva si todavía hay lugar. Mirar y escribir ocurren en la
    /// misma transacción: dos personas no pueden quedarse con el último puesto.
    pub async fn reserve(&self, new: &NewReservation<'_>) -> Result<Reservation, StoreError> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let date = new.date.to_string();
        let closed: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM closures WHERE date = ?)")
            .bind(&date)
            .fetch_one(&mut *tx)
            .await?;
        if closed {
            return Err(StoreError::Closed);
        }
        check_seats(&mut tx, new, &date).await?;
        check_stock(&mut tx, new, &date).await?;
        if let Some(offer) = new.coupon {
            // El último uso de un cupón también se puede pelear.
            let fresh = catalog::coupon(&mut tx, &offer.code).await?;
            fresh.discount(new.quote.subtotal_cents, crate::domain::calendar::now().date())?;
        }
        let sql = "INSERT INTO reservations (code, user_id, name, email, phone, date, start_min, end_min, party, zone_id, \
            experience_id, notes, season_name, subtotal_cents, discount_cents, total_cents, coupon_id, status, payment, \
            hold_until, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
        let code = random_code();
        let (status, payment) = if new.hold.is_some() { ("pendiente", "pendiente") } else { ("confirmada", "en_casa") };
        let id = sqlx::query(sql)
            .bind(&code)
            .bind(new.user_id)
            .bind(new.name)
            .bind(new.email)
            .bind(new.phone)
            .bind(&date)
            .bind(new.start)
            .bind(new.end)
            .bind(new.party)
            .bind(new.zone_id)
            .bind(new.experience_id)
            .bind(new.notes)
            .bind(&new.quote.season)
            .bind(new.quote.subtotal_cents)
            .bind(new.quote.discount_cents)
            .bind(new.quote.total_cents)
            .bind(new.coupon.map(|coupon| coupon.id))
            .bind(status)
            .bind(payment)
            .bind(new.hold.map_or(0, |seconds| now() + seconds))
            .bind(now())
            .execute(&mut *tx)
            .await?
            .last_insert_rowid();
        for (burger, quantity, unit) in &new.items {
            sqlx::query(
                "INSERT INTO reservation_items (reservation_id, burger_id, quantity, unit_cents) VALUES (?, ?, ?, ?)",
            )
            .bind(id)
            .bind(burger.id)
            .bind(quantity)
            .bind(unit)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        self.reservation(&code).await
    }

    pub async fn reservation(&self, code: &str) -> Result<Reservation, StoreError> {
        let row = sqlx::query(&format!("{RESERVATION} WHERE r.code = ?")).bind(code).fetch_one(&self.pool).await?;
        read(&row)
    }

    pub async fn items(&self, reservation: i64) -> Result<Vec<ReservedItem>, StoreError> {
        let sql = "SELECT b.name, i.quantity, i.unit_cents FROM reservation_items i JOIN burgers b ON b.id = i.burger_id \
            WHERE i.reservation_id = ? ORDER BY b.position";
        Ok(sqlx::query_as(sql).bind(reservation).fetch_all(&self.pool).await?)
    }

    /// Las reservas de una cuenta: las que hizo con la sesión abierta.
    pub async fn reservations_of(&self, user: i64) -> Result<Vec<Reservation>, StoreError> {
        self.list("WHERE r.user_id = ? ORDER BY r.date DESC, r.start_min DESC LIMIT 60", &[&user.to_string()]).await
    }

    pub async fn reservations_on(&self, date: Date) -> Result<Vec<Reservation>, StoreError> {
        self.list("WHERE r.date = ? ORDER BY r.start_min, r.id", &[&date.to_string()]).await
    }

    pub async fn search_reservations(&self, text: &str) -> Result<Vec<Reservation>, StoreError> {
        let pattern = like(text);
        let filter = format!(
            "WHERE r.code = upper(?) OR r.name LIKE ? ESCAPE '\\' OR r.email LIKE ? ESCAPE '\\' OR r.phone LIKE ? ESCAPE '\\' \
             ORDER BY r.date DESC, r.start_min DESC LIMIT {MAX_FOUND}"
        );
        self.list(&filter, &[text, &pattern, &pattern, &pattern]).await
    }

    async fn list(&self, filter: &str, values: &[&str]) -> Result<Vec<Reservation>, StoreError> {
        let sql = format!("{RESERVATION} {filter}");
        let query = values.iter().fold(sqlx::query(&sql), |query, value| query.bind(*value));
        query.fetch_all(&self.pool).await?.iter().map(read).collect()
    }

    pub async fn day_totals(&self, date: Date) -> Result<DayTotals, StoreError> {
        let sql = format!(
            "SELECT count(*) AS tables, coalesce(sum(party), 0) AS people, coalesce(sum(total_cents), 0) AS cents \
             FROM reservations WHERE date = ? AND {ACTIVE}"
        );
        Ok(sqlx::query_as(&sql).bind(date.to_string()).fetch_one(&self.pool).await?)
    }

    pub async fn customers(&self, text: &str) -> Result<Vec<Customer>, StoreError> {
        let sql = format!(
            "SELECT max(name) AS name, lower(email) AS email, max(phone) AS phone, \
             sum(status IN ('completada', 'sentada')) AS visits, \
             sum(CASE WHEN status IN ('completada', 'sentada') OR payment = 'pagado' THEN total_cents ELSE 0 END) AS spent_cents, \
             max(date) AS last_date, max(user_id IS NOT NULL) AS has_account FROM reservations \
             WHERE email <> '' AND (name LIKE ?1 ESCAPE '\\' OR email LIKE ?1 ESCAPE '\\' OR phone LIKE ?1 ESCAPE '\\') \
             GROUP BY lower(email) ORDER BY last_date DESC LIMIT {MAX_FOUND}"
        );
        Ok(sqlx::query_as(&sql).bind(like(text)).fetch_all(&self.pool).await?)
    }

    /// Borra los datos personales de un cliente en todas sus reservas pasadas.
    pub async fn erase_customer(&self, email: &str, today: Date) -> Result<u64, StoreError> {
        let sql = "UPDATE reservations SET name = 'Datos borrados', email = '', phone = '', notes = '' \
            WHERE email = ? COLLATE NOCASE AND (date < ? OR status NOT IN ('pendiente', 'confirmada'))";
        Ok(sqlx::query(sql).bind(email).bind(today.to_string()).execute(&self.pool).await?.rows_affected())
    }

    /// Cambia el estado solo si el cambio tiene sentido.
    pub async fn set_status(&self, code: &str, status: &str) -> Result<Reservation, StoreError> {
        let from: &[&str] = match status {
            "sentada" | "no_vino" => &["confirmada"],
            "completada" => &["confirmada", "sentada"],
            "cancelada" => &["pendiente", "confirmada"],
            "confirmada" => &["sentada", "no_vino"],
            _ => &[],
        };
        let current = self.reservation(code).await?;
        if !from.contains(&current.status.as_str()) {
            return Err(StoreError::NotFound);
        }
        // Entre leer y escribir pudo cambiar: se exige el mismo estado de partida.
        let result = sqlx::query("UPDATE reservations SET status = ? WHERE code = ? AND status = ?")
            .bind(status)
            .bind(code)
            .bind(&current.status)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound);
        }
        self.reservation(code).await
    }

    pub async fn set_payment(&self, code: &str, payment: &str, reference: &str) -> Result<(), StoreError> {
        sqlx::query("UPDATE reservations SET payment = ?, payment_ref = ? WHERE code = ?")
            .bind(payment)
            .bind(reference)
            .bind(code)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Aplica un aviso de la pasarela una sola vez. Devuelve la reserva si cambió.
    pub async fn payment_event(
        &self,
        event: &str,
        code: &str,
        step: &PaymentStep,
    ) -> Result<Option<Reservation>, StoreError> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let first = sqlx::query("INSERT INTO payment_events (id, received_at) VALUES (?, ?) ON CONFLICT DO NOTHING")
            .bind(event)
            .bind(now())
            .execute(&mut *tx)
            .await?;
        if first.rows_affected() == 0 {
            return Ok(None);
        }
        let result = match step {
            // Si el pago llegó cuando la mesa ya se había soltado, el dinero se
            // registra igual y la casa decide: por eso no se mira `hold_until`.
            PaymentStep::Paid { reference } => {
                sqlx::query(
                    "UPDATE reservations SET payment = 'pagado', payment_ref = ?, \
                     status = CASE status WHEN 'pendiente' THEN 'confirmada' ELSE status END WHERE code = ? AND payment = 'pendiente'",
                )
                .bind(reference)
                .bind(code)
                .execute(&mut *tx)
                .await?
            }
            PaymentStep::Expired => {
                sqlx::query("UPDATE reservations SET status = 'cancelada' WHERE code = ? AND status = 'pendiente'")
                    .bind(code)
                    .execute(&mut *tx)
                    .await?
            }
        };
        tx.commit().await?;
        if result.rows_affected() == 0 { Ok(None) } else { self.reservation(code).await.map(Some) }
    }

    /// Cierra las que nadie terminó de pagar. Devuelve los días que cambiaron.
    pub async fn release_expired(&self) -> Result<Vec<Date>, StoreError> {
        let sql = "UPDATE reservations SET status = 'cancelada' WHERE status = 'pendiente' AND hold_until <= ? RETURNING date";
        let mut dates: Vec<String> = sqlx::query_scalar(sql).bind(now()).fetch_all(&self.pool).await?;
        dates.sort_unstable();
        dates.dedup();
        dates.iter().map(|date| parse_date(date)).collect()
    }
}

async fn check_seats(
    connection: &mut SqliteConnection,
    new: &NewReservation<'_>,
    date: &str,
) -> Result<(), StoreError> {
    let sql = format!("SELECT start_min, end_min, party FROM reservations WHERE date = ? AND zone_id = ? AND {ACTIVE}");
    let busy: Vec<Busy> = sqlx::query_as(&sql).bind(date).bind(new.zone_id).fetch_all(connection).await?;
    if peak(&busy, new.start, new.end) + new.party > new.seats { Err(StoreError::Full) } else { Ok(()) }
}

async fn check_stock(
    connection: &mut SqliteConnection,
    new: &NewReservation<'_>,
    date: &str,
) -> Result<(), StoreError> {
    let sql = format!(
        "SELECT coalesce(sum(quantity), 0) FROM reservation_items JOIN reservations ON id = reservation_id \
         WHERE burger_id = ? AND date = ? AND {ACTIVE}"
    );
    for (burger, quantity, _) in &new.items {
        let taken: i64 = sqlx::query_scalar(&sql).bind(burger.id).bind(date).fetch_one(&mut *connection).await?;
        if taken + quantity > burger.daily_stock {
            return Err(StoreError::SoldOut(burger.name.clone()));
        }
    }
    Ok(())
}

fn read(row: &SqliteRow) -> Result<Reservation, StoreError> {
    Ok(Reservation {
        id: row.get("id"),
        code: row.get("code"),
        user_id: row.get("user_id"),
        name: row.get("name"),
        email: row.get("email"),
        phone: row.get("phone"),
        date: parse_date(row.get("date"))?,
        start: row.get("start_min"),
        end: row.get("end_min"),
        party: row.get("party"),
        zone: row.get("zone"),
        experience: row.get("experience"),
        experience_slug: row.get("experience_slug"),
        notes: row.get("notes"),
        season: row.get("season_name"),
        subtotal_cents: row.get("subtotal_cents"),
        discount_cents: row.get("discount_cents"),
        total_cents: row.get("total_cents"),
        coupon: row.get("coupon"),
        status: row.get("status"),
        payment: row.get("payment"),
        payment_ref: row.get("payment_ref"),
        hold_until: row.get("hold_until"),
    })
}
