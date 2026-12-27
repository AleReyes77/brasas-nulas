//! Lo que alguien pide al reservar y cómo se revisa.

use jiff::civil::Date;
use serde::Deserialize;

use super::{Checks, Rejection, is_email, is_phone, tidy};

/// Hamburguesas de un mismo tipo que se pueden apartar por persona.
const MAX_PER_PERSON: i64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentChoice {
    #[default]
    EnCasa,
    EnLinea,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    pub burger: String,
    pub quantity: i64,
}

/// Lo que llega del formulario.
#[derive(Debug, Clone, Deserialize)]
pub struct Request {
    pub date: Date,
    pub time: String,
    pub party: i64,
    pub zone: String,
    pub experience: String,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub coupon: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub payment: PaymentChoice,
    #[serde(default)]
    pub accept: bool,
    /// Campo escondido: solo lo llenan los programas que envían basura.
    #[serde(default)]
    pub website: String,
}

impl Request {
    /// Limpia los textos y dice qué falta. No mira cupo ni precios.
    pub fn check(mut self) -> Result<Self, Rejection> {
        self.name = tidy(&self.name);
        self.notes = tidy(&self.notes);
        self.email = tidy(&self.email);
        self.phone = tidy(&self.phone);
        self.coupon = self.coupon.trim().to_uppercase();
        self.items.retain(|item| item.quantity != 0);

        let mut checks = Checks::default();
        checks.require((2..=80).contains(&self.name.chars().count()), "name", "Escribe tu nombre.");
        checks.require(is_email(&self.email), "email", "Escribe un correo válido, como ana@correo.com.");
        checks.require(is_phone(&self.phone), "phone", "Escribe un teléfono con al menos 8 números.");
        checks.require(self.notes.chars().count() <= 400, "notes", "Usa 400 letras como máximo.");
        checks.require(self.party > 0, "party", "Elige cuántas personas vienen.");
        checks.require(self.accept, "accept", "Acepta el uso de tus datos para poder guardar la reserva.");
        checks.require(
            self.items.iter().all(|item| (1..=self.party.max(1) * MAX_PER_PERSON).contains(&item.quantity)),
            "items",
            "Puedes apartar hasta dos de cada una por persona.",
        );
        let mut names: Vec<_> = self.items.iter().map(|item| item.burger.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        checks.require(names.len() == self.items.len(), "items", "Hay una hamburguesa repetida.");
        checks.finish()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> Request {
        serde_json::from_value(serde_json::json!({
            "date": "2027-01-08", "time": "19:30", "party": 2, "zone": "salon", "experience": "a-la-carta",
            "items": [{ "burger": "la-nueve", "quantity": 2 }, { "burger": "la-huerta", "quantity": 0 }],
            "coupon": " capa9 ", "name": "  Ana   Ríos ", "email": " ana@correo.com ", "phone": "+505 8888 0000",
            "accept": true,
        }))
        .expect("solicitud")
    }

    #[test]
    fn a_good_request_is_cleaned() {
        let clean = request().check().expect("válida");
        assert_eq!((clean.name.as_str(), clean.email.as_str()), ("Ana Ríos", "ana@correo.com"));
        assert_eq!(clean.coupon, "CAPA9");
        assert_eq!(clean.items.len(), 1);
        assert_eq!(clean.payment, PaymentChoice::EnCasa);
    }

    #[test]
    fn every_problem_is_reported_at_once() {
        let bad = Request { name: "A".into(), email: "ana".into(), phone: "12".into(), accept: false, ..request() };
        let Rejection(errors) = bad.check().expect_err("inválida");
        let fields: Vec<_> = errors.iter().map(|error| error.field).collect();
        assert_eq!(fields, ["name", "email", "phone", "accept"]);
    }

    #[test]
    fn nobody_can_take_the_whole_kitchen() {
        let item = |burger: &str, quantity| Item { burger: burger.into(), quantity };
        assert!(Request { items: vec![item("la-nueve", 5)], ..request() }.check().is_err());
        assert!(Request { items: vec![item("la-nueve", -1)], ..request() }.check().is_err());
        assert!(Request { items: vec![item("la-nueve", 1), item("la-nueve", 1)], ..request() }.check().is_err());
    }
}
