//! Las tablas que se editan desde el panel, descritas una sola vez.
//!
//! Los nombres de tablas y columnas son constantes de este archivo; lo que
//! escribe la persona siempre viaja como parámetro.

use std::collections::HashMap;

use sqlx::Row;

use super::{Store, StoreError};
use crate::domain::{
    Checks, Rejection,
    calendar::{clock, parse_clock},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// Varias líneas.
    Long,
    /// Identificador para direcciones: minúsculas, números y guiones.
    Slug,
    Whole,
    /// Se escribe en dólares y se guarda en centavos.
    Money,
    Date,
    /// Se escribe `19:30` y se guarda en minutos.
    Clock,
    /// Días como `4567`.
    Weekdays,
    Flag,
    Choice(&'static [&'static str]),
}

#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub optional: bool,
    pub hint: &'static str,
}

#[derive(Debug)]
pub struct Resource {
    /// Nombre de la tabla y también de la dirección en el panel.
    pub table: &'static str,
    pub title: &'static str,
    pub singular: &'static str,
    /// Qué cambia en el sitio al editar esto.
    pub about: &'static str,
    pub order: &'static str,
    /// Columnas que se ven en la lista.
    pub summary: &'static [&'static str],
    pub fields: &'static [Field],
    pub can_add: bool,
}

pub type Values = HashMap<String, String>;

const fn field(name: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { name, label, kind, optional: false, hint: "" }
}
const fn optional(name: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { name, label, kind, optional: true, hint: "" }
}
#[allow(clippy::needless_pass_by_value)] // en una función const no se puede soltar el valor
const fn hint(field: Field, hint: &'static str) -> Field {
    Field { hint, ..field }
}
const VISIBLE: Field = field("visible", "Se muestra en el sitio", Kind::Flag);
const POSITION: Field = field("position", "Orden", Kind::Whole);
const WEEKDAYS: Field =
    hint(field("weekdays", "Días", Kind::Weekdays), "1 es lunes y 7 domingo. Jueves a sábado: 456.");

pub const RESOURCES: &[Resource] = &[
    Resource {
        table: "burgers",
        title: "Hamburguesas",
        singular: "hamburguesa",
        about: "Precio, cantidad por día y textos. Los cambios se ven al momento.",
        order: "position, id",
        summary: &["name", "price_cents", "daily_stock", "visible"],
        can_add: true,
        fields: &[
            field("name", "Nombre", Kind::Text),
            field("slug", "Dirección", Kind::Slug),
            field("tagline", "Frase corta", Kind::Text),
            field("description", "Descripción", Kind::Long),
            hint(field("layers", "Capas", Kind::Long), "Una por línea, de arriba abajo."),
            optional("allergens", "Alérgenos", Kind::Text),
            field("price_cents", "Precio (US$)", Kind::Money),
            hint(field("daily_stock", "Cuántas se hacen al día", Kind::Whole), "Con 0 aparece agotada."),
            hint(field("image", "Foto", Kind::Slug), "Nombre del archivo en static/img, sin tamaño ni extensión."),
            POSITION,
            VISIBLE,
        ],
    },
    Resource {
        table: "dishes",
        title: "Carta",
        singular: "plato",
        about: "Entradas, guarniciones, postres y bebidas.",
        order: "position, id",
        summary: &["name", "section", "price_cents", "visible"],
        can_add: true,
        fields: &[
            field("name", "Nombre", Kind::Text),
            field("section", "Sección", Kind::Choice(&["entradas", "guarniciones", "postres", "bebidas"])),
            field("description", "Descripción", Kind::Long),
            field("price_cents", "Precio (US$)", Kind::Money),
            optional("image", "Foto", Kind::Slug),
            POSITION,
            VISIBLE,
        ],
    },
    Resource {
        table: "experiences",
        title: "Experiencias",
        singular: "experiencia",
        about: "Lo que se puede reservar, cuánto dura y qué días existe.",
        order: "position, id",
        summary: &["name", "price_cents", "minutes", "weekdays", "visible"],
        can_add: true,
        fields: &[
            field("name", "Nombre", Kind::Text),
            field("slug", "Dirección", Kind::Slug),
            field("summary", "Frase corta", Kind::Text),
            field("description", "Descripción", Kind::Long),
            hint(field("price_cents", "Precio por persona (US$)", Kind::Money), "Con 0 solo se reserva la mesa."),
            field("minutes", "Duración en minutos", Kind::Whole),
            field("min_party", "Personas, mínimo", Kind::Whole),
            field("max_party", "Personas, máximo", Kind::Whole),
            WEEKDAYS,
            hint(field("from_min", "Primera hora de inicio", Kind::Clock), "00:00 si no tiene límite."),
            hint(field("to_min", "Última hora de inicio", Kind::Clock), "24:00 si no tiene límite."),
            field("image", "Foto", Kind::Slug),
            POSITION,
            VISIBLE,
        ],
    },
    Resource {
        table: "zones",
        title: "Zonas",
        singular: "zona",
        about: "Dónde se sienta la gente y cuántos lugares hay.",
        order: "position, id",
        summary: &["name", "seats", "visible"],
        can_add: true,
        fields: &[
            field("name", "Nombre", Kind::Text),
            field("slug", "Dirección", Kind::Slug),
            field("description", "Descripción", Kind::Text),
            field("seats", "Lugares", Kind::Whole),
            POSITION,
            VISIBLE,
        ],
    },
    Resource {
        table: "seasons",
        title: "Temporadas",
        singular: "temporada",
        about: "Suben o bajan todos los precios entre dos fechas.",
        order: "starts_on",
        summary: &["name", "percent", "starts_on", "ends_on", "visible"],
        can_add: true,
        fields: &[
            field("name", "Nombre", Kind::Text),
            optional("note", "Texto para el sitio", Kind::Long),
            hint(field("percent", "Cambio en el precio (%)", Kind::Whole), "10 sube y -10 baja."),
            field("starts_on", "Desde", Kind::Date),
            field("ends_on", "Hasta", Kind::Date),
            WEEKDAYS,
            VISIBLE,
        ],
    },
    Resource {
        table: "coupons",
        title: "Cupones",
        singular: "cupón",
        about: "Descuentos que se escriben al reservar.",
        order: "id",
        summary: &["code", "kind", "value", "ends_on", "visible"],
        can_add: true,
        fields: &[
            field("code", "Código", Kind::Text),
            field("description", "Descripción", Kind::Long),
            field("kind", "Tipo", Kind::Choice(&["porcentaje", "monto"])),
            hint(field("value", "Valor", Kind::Whole), "Un porcentaje, o centavos si es un monto: 500 son US$5."),
            field("min_total_cents", "Compra mínima (US$)", Kind::Money),
            field("starts_on", "Desde", Kind::Date),
            field("ends_on", "Hasta", Kind::Date),
            hint(field("max_uses", "Usos en total", Kind::Whole), "0 si no tiene límite."),
            field("public", "Se anuncia en el sitio", Kind::Flag),
            field("visible", "Está activo", Kind::Flag),
        ],
    },
    Resource {
        table: "closures",
        title: "Días cerrados",
        singular: "día cerrado",
        about: "Feriados o eventos privados. Ese día no se puede reservar.",
        order: "date",
        summary: &["date", "reason"],
        can_add: true,
        fields: &[field("date", "Fecha", Kind::Date), optional("reason", "Motivo", Kind::Text)],
    },
    Resource {
        table: "reviews",
        title: "Opiniones",
        singular: "opinión",
        about: "Llegan de quienes vinieron. Se publican cuando las marcas como visibles.",
        order: "visible, created_at DESC",
        summary: &["name", "rating", "body", "sample", "visible"],
        can_add: false,
        fields: &[field("name", "Nombre", Kind::Text), field("body", "Texto", Kind::Long), VISIBLE],
    },
];

pub fn find(table: &str) -> Option<&'static Resource> {
    RESOURCES.iter().find(|resource| resource.table == table)
}

impl Resource {
    fn columns(&self) -> String {
        let mut names: Vec<_> = self.fields.iter().map(|field| field.name).collect();
        names.extend(self.summary.iter().filter(|name| !self.fields.iter().any(|field| field.name == **name)));
        // Todo sale como texto: el panel lo muestra tal cual.
        names.iter().map(|name| format!("CAST({name} AS TEXT) AS {name}")).collect::<Vec<_>>().join(", ")
    }

    pub fn label(&self, name: &str) -> &'static str {
        match name {
            "rating" => "Nota",
            "sample" => "De muestra",
            "visible" => "Visible",
            _ => self.fields.iter().find(|field| field.name == name).map_or("", |field| field.label),
        }
    }

    pub fn kind(&self, name: &str) -> Kind {
        match name {
            "sample" => Kind::Flag,
            _ => self.fields.iter().find(|field| field.name == name).map_or(Kind::Text, |field| field.kind),
        }
    }
}

/// Un valor guardado, como se escribe en el formulario.
pub fn to_form(kind: Kind, stored: &str) -> String {
    let number = || stored.parse::<i64>().unwrap_or_default();
    match kind {
        Kind::Money => format!("{}.{:02}", number() / 100, number() % 100),
        Kind::Clock if number() == 1440 => "24:00".into(),
        Kind::Clock => clock(number()),
        _ => stored.to_owned(),
    }
}

enum Stored {
    Text(String),
    Number(i64),
}

/// Del formulario a la base. `None` si no se entiende.
fn from_form(field: &Field, written: &str) -> Option<Stored> {
    let written = written.trim();
    if written.is_empty() && field.optional {
        return Some(Stored::Text(String::new()));
    }
    let limit = if field.kind == Kind::Long { 1200 } else { 160 };
    match field.kind {
        Kind::Flag => Some(Stored::Number(i64::from(matches!(written, "1" | "on")))),
        Kind::Text | Kind::Long => (!written.is_empty() && written.chars().count() <= limit)
            .then(|| Stored::Text(written.replace("\r\n", "\n"))),
        Kind::Slug => {
            let valid = !written.is_empty()
                && written.len() <= 60
                && written.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            valid.then(|| Stored::Text(written.to_owned()))
        }
        Kind::Whole => {
            written.parse().ok().filter(|value| (-1_000_000..=1_000_000).contains(value)).map(Stored::Number)
        }
        Kind::Money => parse_money(written).map(Stored::Number),
        Kind::Date => written.parse::<jiff::civil::Date>().ok().map(|date| Stored::Text(date.to_string())),
        Kind::Clock => parse_clock(written).map(Stored::Number),
        Kind::Weekdays => {
            let valid = !written.is_empty() && written.len() <= 7 && written.chars().all(|c| ('1'..='7').contains(&c));
            valid.then(|| Stored::Text(written.to_owned()))
        }
        Kind::Choice(options) => options.contains(&written).then(|| Stored::Text(written.to_owned())),
    }
}

fn parse_money(written: &str) -> Option<i64> {
    let written = written.trim_start_matches('$').replace(',', ".");
    let (whole, cents) = written.split_once('.').unwrap_or((&written, "0"));
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(cents) || cents.len() > 2 || whole.len() > 5 {
        return None;
    }
    let cents: i64 = format!("{cents:0<2}").parse().ok()?;
    Some(whole.parse::<i64>().ok()? * 100 + cents)
}

impl Store {
    pub async fn rows(&self, resource: &Resource) -> Result<Vec<(i64, Values)>, StoreError> {
        let sql = format!(
            "SELECT id AS id, {} FROM {} ORDER BY {} LIMIT 500",
            resource.columns(),
            resource.table,
            resource.order
        );
        let rows = sqlx::query(&sql).fetch_all(&self.pool).await?;
        Ok(rows.iter().map(|row| (row.get("id"), values(resource, row))).collect())
    }

    pub async fn row(&self, resource: &Resource, id: i64) -> Result<Values, StoreError> {
        let sql = format!("SELECT {} FROM {} WHERE id = ?", resource.columns(), resource.table);
        Ok(values(resource, &sqlx::query(&sql).bind(id).fetch_one(&self.pool).await?))
    }

    /// Crea o corrige una fila. El primer resultado son los errores del formulario.
    pub async fn save_row(
        &self,
        resource: &Resource,
        id: Option<i64>,
        form: &Values,
    ) -> Result<Result<(), Rejection>, StoreError> {
        let mut checks = Checks::default();
        let mut stored = Vec::new();
        for field in resource.fields {
            let value = from_form(field, form.get(field.name).map_or("", String::as_str));
            checks.require(value.is_some(), field.name, "Revisa este dato: no tiene el formato esperado.");
            stored.extend(value);
        }
        if let Err(rejection) = checks.finish() {
            return Ok(Err(rejection));
        }
        let names: Vec<_> = resource.fields.iter().map(|field| field.name).collect();
        let sql = if id.is_some() {
            format!("UPDATE {} SET {} = ? WHERE id = ?", resource.table, names.join(" = ?, "))
        } else {
            let marks = vec!["?"; names.len()].join(", ");
            format!("INSERT INTO {} ({}) VALUES ({marks})", resource.table, names.join(", "))
        };
        let query = stored.into_iter().fold(sqlx::query(&sql), |query, value| match value {
            Stored::Text(text) => query.bind(text),
            Stored::Number(number) => query.bind(number),
        });
        let query = if let Some(id) = id { query.bind(id) } else { query };
        match query.execute(&self.pool).await {
            Ok(result) if result.rows_affected() == 0 => Err(StoreError::NotFound),
            Ok(_) => Ok(Ok(())),
            // Una regla de la tabla: fechas al revés, un valor fuera de rango…
            Err(sqlx::Error::Database(cause)) if cause.is_check_violation() => {
                Ok(Err(reject(resource, "Hay un valor fuera de rango.")))
            }
            Err(sqlx::Error::Database(cause)) if cause.is_unique_violation() => {
                Ok(Err(reject(resource, "Ya existe otro igual.")))
            }
            Err(error) => Err(error.into()),
        }
    }

    /// Borra una fila. Si algo depende de ella devuelve `Duplicate`: se puede ocultar.
    pub async fn delete_row(&self, resource: &Resource, id: i64) -> Result<(), StoreError> {
        let result =
            sqlx::query(&format!("DELETE FROM {} WHERE id = ?", resource.table)).bind(id).execute(&self.pool).await;
        match result {
            Ok(result) if result.rows_affected() == 0 => Err(StoreError::NotFound),
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(cause)) if cause.is_foreign_key_violation() => Err(StoreError::Duplicate),
            Err(error) => Err(error.into()),
        }
    }
}

fn reject(resource: &Resource, message: &str) -> Rejection {
    let field = resource.fields.first().map_or("", |field| field.name);
    Rejection(vec![crate::domain::FieldError { field, message: message.to_owned() }])
}

fn values(resource: &Resource, row: &sqlx::sqlite::SqliteRow) -> Values {
    let names = resource.fields.iter().map(|field| field.name).chain(resource.summary.iter().copied());
    names
        .map(|name| {
            (name.to_owned(), to_form(resource.kind(name), &row.get::<Option<String>, _>(name).unwrap_or_default()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_accepts_the_usual_ways_of_writing_it() {
        for (written, cents) in [("16.50", 16_50), ("16,5", 16_50), ("$72", 72_00), ("0", 0)] {
            assert_eq!(parse_money(written), Some(cents), "{written}");
        }
        for bad in ["", "-3", "16.505", "gratis", "1e9", ".5", "999999"] {
            assert_eq!(parse_money(bad), None, "{bad}");
        }
    }

    #[test]
    fn stored_values_round_trip() {
        assert_eq!(to_form(Kind::Money, "1605"), "16.05");
        assert_eq!(to_form(Kind::Clock, "1110"), "18:30");
        assert_eq!(to_form(Kind::Clock, "1440"), "24:00");
    }

    #[test]
    fn every_summary_column_has_a_label() {
        for resource in RESOURCES {
            for name in resource.summary {
                assert!(!resource.label(name).is_empty(), "{}.{name}", resource.table);
            }
        }
    }
}
