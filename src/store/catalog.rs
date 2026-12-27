//! Carta, experiencias, zonas, temporadas, cupones y galería.

use jiff::civil::Date;
use serde::Serialize;
use sqlx::{FromRow, Row, SqliteConnection, sqlite::SqliteRow};

use super::{Store, StoreError, parse_date};
use crate::domain::pricing::{Coupon, Discount, Season};

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Burger {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub layers: String,
    pub allergens: String,
    pub price_cents: i64,
    pub daily_stock: i64,
    pub image: String,
}

impl Burger {
    pub fn layer_list(&self) -> Vec<&str> {
        self.layers.lines().map(str::trim).filter(|layer| !layer.is_empty()).collect()
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Dish {
    pub section: String,
    pub name: String,
    pub description: String,
    pub price_cents: i64,
    pub image: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Zone {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub seats: i64,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Experience {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub summary: String,
    pub description: String,
    pub minutes: i64,
    pub price_cents: i64,
    pub min_party: i64,
    pub max_party: i64,
    pub weekdays: String,
    pub from_min: i64,
    pub to_min: i64,
    pub zone_id: Option<i64>,
    pub image: String,
}

impl Experience {
    /// Sin zona fija, ocurre en cualquiera.
    pub fn happens_in(&self, zone: &Zone) -> bool {
        self.zone_id.is_none_or(|only| only == zone.id)
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Media {
    pub id: i64,
    pub kind: String,
    pub file: String,
    pub poster: String,
    pub alt: String,
    pub credit: String,
    pub width: i64,
    pub height: i64,
    pub uploaded: bool,
    pub visible: bool,
}

/// Un cupón que la casa anuncia en el sitio.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Offer {
    pub code: String,
    pub description: String,
    pub ends_on: String,
}

const EXPERIENCE: &str = "SELECT id, slug, name, summary, description, minutes, price_cents, min_party, max_party, \
    weekdays, from_min, to_min, zone_id, image FROM experiences WHERE visible = 1";
const BURGER: &str = "SELECT id, slug, name, tagline, description, layers, allergens, price_cents, daily_stock, image \
    FROM burgers WHERE visible = 1";
const ZONE: &str = "SELECT id, slug, name, description, seats FROM zones WHERE visible = 1";
const COUPON: &str = "SELECT id, code, description, kind, value, min_total_cents, starts_on, ends_on, max_uses, \
    (SELECT count(*) FROM reservations r WHERE r.coupon_id = coupons.id AND r.status NOT IN ('cancelada')) AS uses \
    FROM coupons WHERE visible = 1 AND code = ?";

impl Store {
    pub async fn burgers(&self) -> Result<Vec<Burger>, StoreError> {
        Ok(sqlx::query_as(&format!("{BURGER} ORDER BY position, id")).fetch_all(&self.pool).await?)
    }

    pub async fn burger(&self, slug: &str) -> Result<Burger, StoreError> {
        Ok(sqlx::query_as(&format!("{BURGER} AND slug = ?")).bind(slug).fetch_one(&self.pool).await?)
    }

    pub async fn dishes(&self) -> Result<Vec<Dish>, StoreError> {
        let sql =
            "SELECT section, name, description, price_cents, image FROM dishes WHERE visible = 1 ORDER BY position, id";
        Ok(sqlx::query_as(sql).fetch_all(&self.pool).await?)
    }

    pub async fn zones(&self) -> Result<Vec<Zone>, StoreError> {
        Ok(sqlx::query_as(&format!("{ZONE} ORDER BY position, id")).fetch_all(&self.pool).await?)
    }

    pub async fn zone(&self, slug: &str) -> Result<Zone, StoreError> {
        Ok(sqlx::query_as(&format!("{ZONE} AND slug = ?")).bind(slug).fetch_one(&self.pool).await?)
    }

    pub async fn experiences(&self) -> Result<Vec<Experience>, StoreError> {
        Ok(sqlx::query_as(&format!("{EXPERIENCE} ORDER BY position, id")).fetch_all(&self.pool).await?)
    }

    pub async fn experience(&self, slug: &str) -> Result<Experience, StoreError> {
        Ok(sqlx::query_as(&format!("{EXPERIENCE} AND slug = ?")).bind(slug).fetch_one(&self.pool).await?)
    }

    pub async fn seasons(&self) -> Result<Vec<Season>, StoreError> {
        let sql = "SELECT name, note, starts_on, ends_on, weekdays, percent FROM seasons WHERE visible = 1 ORDER BY starts_on";
        sqlx::query(sql).fetch_all(&self.pool).await?.iter().map(season).collect()
    }

    pub async fn coupon(&self, code: &str) -> Result<Coupon, StoreError> {
        let mut connection = self.pool.acquire().await?;
        coupon(&mut connection, code).await
    }

    pub async fn offers(&self, today: Date) -> Result<Vec<Offer>, StoreError> {
        let sql = "SELECT code, description, ends_on FROM coupons \
            WHERE visible = 1 AND public = 1 AND ? BETWEEN starts_on AND ends_on ORDER BY id";
        Ok(sqlx::query_as(sql).bind(today.to_string()).fetch_all(&self.pool).await?)
    }

    pub async fn closures(&self) -> Result<Vec<Date>, StoreError> {
        let dates: Vec<String> = sqlx::query_scalar("SELECT date FROM closures").fetch_all(&self.pool).await?;
        dates.iter().map(|date| parse_date(date)).collect()
    }

    pub async fn gallery(&self, everything: bool) -> Result<Vec<Media>, StoreError> {
        let sql = "SELECT id, kind, file, poster, alt, credit, width, height, uploaded, visible FROM media \
            WHERE visible = 1 OR ? ORDER BY position, id";
        Ok(sqlx::query_as(sql).bind(everything).fetch_all(&self.pool).await?)
    }

    pub async fn add_media(&self, kind: &str, file: &str, alt: &str, size: (i64, i64)) -> Result<(), StoreError> {
        let sql = "INSERT INTO media (kind, file, alt, width, height, uploaded, position) \
            VALUES (?, ?, ?, ?, ?, 1, (SELECT coalesce(max(position), 0) + 1 FROM media))";
        sqlx::query(sql).bind(kind).bind(file).bind(alt).bind(size.0).bind(size.1).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn show_media(&self, id: i64, visible: bool) -> Result<(), StoreError> {
        sqlx::query("UPDATE media SET visible = ? WHERE id = ?").bind(visible).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    /// Quita una entrada de la galería. Devuelve el archivo si se había subido
    /// desde el panel, para poder borrarlo del disco.
    pub async fn remove_media(&self, id: i64) -> Result<Option<String>, StoreError> {
        let sql = "DELETE FROM media WHERE id = ? RETURNING file, uploaded";
        let row = sqlx::query(sql).bind(id).fetch_one(&self.pool).await?;
        Ok(row.get::<bool, _>("uploaded").then(|| row.get("file")))
    }
}

pub(super) async fn coupon(connection: &mut SqliteConnection, code: &str) -> Result<Coupon, StoreError> {
    let row = sqlx::query(COUPON).bind(code).fetch_optional(connection).await?;
    let row = row.ok_or(StoreError::Coupon(crate::domain::pricing::CouponError::Unknown))?;
    let value = row.get("value");
    Ok(Coupon {
        id: row.get("id"),
        code: row.get("code"),
        description: row.get("description"),
        discount: if row.get::<&str, _>("kind") == "monto" {
            Discount::Amount(value)
        } else {
            Discount::Percent(value)
        },
        min_total: row.get("min_total_cents"),
        starts_on: parse_date(row.get("starts_on"))?,
        ends_on: parse_date(row.get("ends_on"))?,
        max_uses: row.get("max_uses"),
        uses: row.get("uses"),
    })
}

fn season(row: &SqliteRow) -> Result<Season, StoreError> {
    Ok(Season {
        name: row.get("name"),
        note: row.get("note"),
        starts_on: parse_date(row.get("starts_on"))?,
        ends_on: parse_date(row.get("ends_on"))?,
        weekdays: row.get("weekdays"),
        percent: row.get("percent"),
    })
}
