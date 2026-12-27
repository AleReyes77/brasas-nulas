//! Lo que comparten las plantillas: el marco de la página y los filtros.

use super::AppState;
use crate::{config::Contact, domain::calendar, services::house::House};

pub const ADDRESS: &str = "Carretera a Masaya, Managua, Nicaragua";
pub const LATITUDE: f64 = 12.1195;
pub const LONGITUDE: f64 = -86.2606;

/// Lo que necesita `base.html` en cualquier página.
pub struct Shell {
    pub css: String,
    pub js: String,
    pub title: String,
    pub description: String,
    pub url: String,
    pub image: String,
    /// Nombre de la página para el navegador: decide qué partes se encienden.
    pub page: &'static str,
    /// Las páginas personales no deben aparecer en buscadores.
    pub indexed: bool,
    pub contact: Contact,
    /// `Abierto hasta las 22:00`, `Hoy cerramos`…
    pub today: String,
    /// Datos estructurados para buscadores, ya en JSON.
    pub structured: Option<String>,
}

impl Shell {
    pub fn new(state: &AppState, page: &'static str, path: &str, title: &str, description: &str) -> Self {
        let config = &state.house.config;
        Self {
            css: state.assets.url("app.css"),
            js: state.assets.url("app.js"),
            title: title.to_owned(),
            description: description.to_owned(),
            url: format!("{}{path}", config.base_url),
            image: format!("{}/static/img/compartir.webp", config.base_url),
            page,
            indexed: true,
            contact: config.contact.clone(),
            today: today_line(),
            structured: None,
        }
    }

    pub fn private(mut self) -> Self {
        self.indexed = false;
        self
    }

    pub fn describing(mut self, structured: &serde_json::Value) -> Self {
        // Dentro de un <script>, un «<» podría cerrarlo antes de tiempo.
        self.structured = Some(structured.to_string().replace('<', "\\u003c"));
        self
    }

    /// Enlaces a redes que la casa haya configurado.
    pub fn socials(&self) -> Vec<(&'static str, &str)> {
        [("Instagram", &self.contact.instagram), ("TikTok", &self.contact.tiktok), ("Facebook", &self.contact.facebook)]
            .into_iter()
            .filter(|(_, url)| url.starts_with("https://"))
            .map(|(name, url)| (name, url.as_str()))
            .collect()
    }
}

/// Cómo está la casa en este momento.
fn today_line() -> String {
    let (today, minute) = (House::today(), calendar::minute_of_day(&calendar::now()));
    match calendar::opening(today) {
        Some((open, _)) if minute < open => format!("Hoy abrimos a las {}", calendar::clock(open)),
        Some((_, close)) if minute < close => format!("Abierto hasta {}", closing(close)),
        Some(_) => "Ya cerramos por hoy".into(),
        None => "Los lunes descansa la brasa".into(),
    }
}

fn closing(minute: i64) -> String {
    if minute == 24 * 60 { "medianoche".into() } else { format!("las {}", calendar::clock(minute)) }
}

pub mod filters {
    //! Filtros que se usan dentro de las plantillas.
    #![allow(clippy::unnecessary_wraps, clippy::trivially_copy_pass_by_ref)]

    use askama::{Result, Values};

    use crate::domain::{calendar, money};

    pub fn usd(cents: &i64, _: &dyn Values) -> Result<String> {
        Ok(money::dollars(*cents))
    }

    pub fn hora(minute: &i64, _: &dyn Values) -> Result<String> {
        Ok(calendar::clock(*minute))
    }

    pub fn fecha(date: &jiff::civil::Date, _: &dyn Values) -> Result<String> {
        Ok(calendar::long_date(*date))
    }

    /// `2027-01-06` se lee `6 de enero`, venga como fecha o como texto.
    pub fn dia(date: impl std::fmt::Display, _: &dyn Values) -> Result<String> {
        let text = date.to_string();
        let parsed = text.parse::<jiff::civil::Date>();
        Ok(parsed.map_or(text, |date| format!("{} de {}", date.day(), calendar::month_name(date))))
    }

    /// `456` se lee `jueves, viernes y sábado`.
    pub fn dias(weekdays: &str, _: &dyn Values) -> Result<String> {
        const NAMES: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
        let days: Vec<_> =
            weekdays.chars().filter_map(|day| NAMES.get(day.to_digit(10)?.checked_sub(1)? as usize)).copied().collect();
        Ok(match days.as_slice() {
            [] => String::new(),
            [_, _, _, _, _, _, _] => "todos los días que abrimos".into(),
            [only] => (*only).into(),
            [first, .., last] if days.len() > 3 => format!("{first} a {last}"),
            [start @ .., last] => format!("{} y {last}", start.join(", ")),
        })
    }

    /// Cómo se llama un estado guardado.
    pub fn estado(value: &str, _: &dyn Values) -> Result<&'static str> {
        Ok(match value {
            "pendiente" => "Falta el pago",
            "confirmada" => "Confirmada",
            "sentada" => "En la mesa",
            "completada" => "Terminada",
            "no_vino" => "No vino",
            "cancelada" => "Cancelada",
            "en_casa" => "Paga en la casa",
            "pagado" => "Pagado en línea",
            "reembolso" => "Devolución por revisar",
            "reembolsado" => "Pago devuelto",
            _ => "Sin pago",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::filters::{dia, dias};

    #[test]
    fn weekdays_read_like_a_sentence() {
        let read = |list| dias(list, &()).expect("días");
        assert_eq!(read("456"), "jueves, viernes y sábado");
        assert_eq!(read("67"), "sábado y domingo");
        assert_eq!(read("234567"), "martes a domingo");
        assert_eq!(read("1234567"), "todos los días que abrimos");
        assert_eq!(dia("2027-01-06", &()).expect("día"), "6 de enero");
    }
}
