//! Correos de confirmación. Se guardan primero y se envían aparte: reservar no
//! espera al servidor de correo, y si este falla se vuelve a intentar.

use std::time::Duration;

use anyhow::Context;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
};

use crate::{
    domain::{
        calendar::{FREE_CANCEL_HOURS, clock, long_date},
        money::dollars,
    },
    store::{Letter, Reservation, ReservedItem, Store},
};

pub struct Postman {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl Postman {
    pub fn new(url: &str, from: &str) -> anyhow::Result<Self> {
        let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(url)
            .context("SMTP_URL no es válida")?
            .timeout(Some(Duration::from_secs(20)))
            .build();
        Ok(Self { transport, from: from.parse().context("MAIL_FROM no es válido")? })
    }

    /// Revisa cada pocos segundos si hay correos por salir.
    pub async fn deliver_forever(self, store: Store) {
        let mut pause = tokio::time::interval(Duration::from_secs(10));
        loop {
            pause.tick().await;
            match store.due_letters().await {
                Ok(letters) => {
                    for letter in letters {
                        self.deliver(&store, &letter).await;
                    }
                }
                Err(error) => tracing::error!(%error, "no se pudieron leer los correos por enviar"),
            }
        }
    }

    async fn deliver(&self, store: &Store, letter: &Letter) {
        let sent = match self.message(letter) {
            Ok(message) => self.transport.send(message).await.map(|_| ()).map_err(anyhow::Error::from),
            Err(error) => Err(error),
        };
        let saved = match sent {
            Ok(()) => store.letter_sent(letter.id).await,
            Err(error) => {
                tracing::warn!(
                    error = format!("{error:#}"),
                    id = letter.id,
                    "un correo no salió; se intentará de nuevo"
                );
                store.letter_failed(letter).await
            }
        };
        if let Err(error) = saved {
            tracing::error!(%error, id = letter.id, "no se pudo anotar el resultado de un correo");
        }
    }

    fn message(&self, letter: &Letter) -> anyhow::Result<Message> {
        Ok(Message::builder()
            .from(self.from.clone())
            .to(letter.recipient.parse()?)
            .subject(&letter.subject)
            .header(ContentType::TEXT_PLAIN)
            .body(letter.body.clone())?)
    }
}

/// Asunto y texto de la confirmación.
pub fn confirmation(reservation: &Reservation, items: &[ReservedItem], base_url: &str) -> (String, String) {
    let when = format!("{} a las {}", long_date(reservation.date), clock(reservation.start));
    let first_name = reservation.name.split(' ').next().unwrap_or_default();
    let mut lines = vec![
        format!("Hola, {first_name}."),
        String::new(),
        format!("Tu mesa está lista para el {when}."),
        String::new(),
        format!("Experiencia: {}", reservation.experience),
        format!("Lugar: {}", reservation.zone),
        format!("Personas: {}", reservation.party),
    ];
    if !items.is_empty() {
        let list: Vec<_> = items.iter().map(|item| format!("{} × {}", item.quantity, item.name)).collect();
        lines.push(format!("Apartadas: {}", list.join(", ")));
    }
    if reservation.total_cents > 0 {
        let how = if reservation.payment == "pagado" { "ya pagado" } else { "se paga en la casa" };
        lines.push(format!("Total: {}, {how}", dollars(reservation.total_cents)));
    }
    lines.extend([
        String::new(),
        format!("Código: {}", reservation.code),
        "Ver, guardar en tu calendario o cancelar:".to_owned(),
        format!("{base_url}/reserva/{}", reservation.code),
        String::new(),
        format!("Puedes cancelar sin costo hasta {FREE_CANCEL_HOURS} horas antes."),
        String::new(),
        "Brasas Nulas".to_owned(),
    ]);
    (format!("Tu mesa en Brasas Nulas: {when}"), lines.join("\n"))
}

pub fn cancellation(reservation: &Reservation) -> (String, String) {
    let when = format!("{} a las {}", long_date(reservation.date), clock(reservation.start));
    let refund = match reservation.payment.as_str() {
        "reembolsado" => "\n\nDevolvimos el pago completo a tu tarjeta. El banco puede tardar unos días en mostrarlo.",
        "reembolso" => "\n\nLa casa revisará la devolución de tu pago y te escribirá.",
        _ => "",
    };
    let subject = "Cancelamos tu mesa en Brasas Nulas".to_owned();
    (
        subject,
        format!(
            "Tu mesa del {when} quedó cancelada.{refund}\n\nCuando quieras volver, aquí estaremos.\n\nBrasas Nulas"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_confirmation_has_what_matters() {
        let reservation = Reservation {
            id: 1,
            code: "ABCDEFGHJ".into(),
            user_id: None,
            name: "Ana Ríos".into(),
            email: "ana@correo.com".into(),
            phone: String::new(),
            date: jiff::civil::date(2027, 1, 8),
            start: 1170,
            end: 1260,
            party: 2,
            zone: "Salón".into(),
            experience: "Mesa a la carta".into(),
            experience_slug: "a-la-carta".into(),
            notes: String::new(),
            season: String::new(),
            subtotal_cents: 33_00,
            discount_cents: 0,
            total_cents: 33_00,
            coupon: String::new(),
            status: "confirmada".into(),
            payment: "en_casa".into(),
            payment_ref: String::new(),
            hold_until: 0,
        };
        let items = [ReservedItem { name: "La Nueve".into(), quantity: 2, unit_cents: 16_50 }];
        let (subject, body) = confirmation(&reservation, &items, "https://brasa.test");
        assert_eq!(subject, "Tu mesa en Brasas Nulas: viernes 8 de enero a las 19:30");
        for part in ["Hola, Ana.", "2 × La Nueve", "$33, se paga en la casa", "https://brasa.test/reserva/ABCDEFGHJ"] {
            assert!(body.contains(part), "falta «{part}»");
        }
    }
}
