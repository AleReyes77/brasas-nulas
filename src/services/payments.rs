//! Pago en línea con Stripe Checkout.
//!
//! La tarjeta se escribe en la página de Stripe: por este servidor nunca pasan
//! sus datos. El pago se da por hecho cuando llega el aviso firmado, no cuando
//! la persona regresa al sitio.

use std::time::Duration;

use anyhow::{Context, bail};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;

use crate::{
    config::StripeKeys,
    store::{PaymentStep, Reservation},
};

/// Stripe exige al menos 30 minutos para una página de pago.
pub const HOLD_SECONDS: i64 = 31 * 60;
/// Diferencia de reloj que se tolera en un aviso.
const TOLERANCE: i64 = 5 * 60;

#[derive(Clone)]
pub struct Gateway {
    keys: StripeKeys,
    client: reqwest::Client,
}

#[derive(Deserialize)]
struct Session {
    url: String,
}

#[derive(Debug, Deserialize)]
struct Event {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    data: EventData,
}

#[derive(Debug, Deserialize)]
struct EventData {
    object: Checkout,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Checkout {
    client_reference_id: Option<String>,
    payment_status: Option<String>,
    payment_intent: Option<String>,
}

/// Un aviso ya comprobado que cambia una reserva.
#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    pub event: String,
    pub code: String,
    pub step: PaymentStep,
}

impl Gateway {
    pub fn new(keys: StripeKeys) -> anyhow::Result<Self> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(12)).build()?;
        Ok(Self { keys, client })
    }

    /// Abre una página de pago y devuelve su dirección.
    pub async fn checkout(&self, reservation: &Reservation, base_url: &str) -> anyhow::Result<String> {
        let back = format!("{base_url}/reserva/{}", reservation.code);
        let title = format!("{} para {} en Brasas Nulas", reservation.experience, reservation.party);
        let form = [
            ("mode", "payment".to_owned()),
            ("locale", "es".to_owned()),
            ("client_reference_id", reservation.code.clone()),
            ("customer_email", reservation.email.clone()),
            ("success_url", format!("{back}?pago=recibido")),
            ("cancel_url", format!("{back}?pago=pendiente")),
            ("expires_at", (reservation.hold_until - 30).to_string()),
            ("line_items[0][quantity]", "1".to_owned()),
            ("line_items[0][price_data][currency]", "usd".to_owned()),
            ("line_items[0][price_data][unit_amount]", reservation.total_cents.to_string()),
            ("line_items[0][price_data][product_data][name]", title),
        ];
        // Con la misma llave, repetir el envío no crea otro cobro.
        let session: Session =
            self.post("/v1/checkout/sessions", &form, &format!("pagar-{}", reservation.code)).await?;
        Ok(session.url)
    }

    /// Devuelve el dinero completo de un pago.
    pub async fn refund(&self, reservation: &Reservation) -> anyhow::Result<()> {
        let form = [("payment_intent", reservation.payment_ref.clone())];
        let _: serde_json::Value = self.post("/v1/refunds", &form, &format!("devolver-{}", reservation.code)).await?;
        Ok(())
    }

    async fn post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        form: &[(&str, String)],
        key: &str,
    ) -> anyhow::Result<T> {
        let request = self.client.post(format!("{}{path}", self.keys.api_base)).bearer_auth(&self.keys.secret);
        let response =
            request.header("Idempotency-Key", key).form(form).send().await.context("la pasarela no respondió")?;
        let status = response.status();
        if !status.is_success() {
            let detail = response.text().await.unwrap_or_default();
            bail!("la pasarela respondió {status}: {}", detail.chars().take(400).collect::<String>());
        }
        response.json().await.context("respuesta de la pasarela sin el formato esperado")
    }

    /// Comprueba la firma y traduce el aviso. `Ok(None)`: es de otro tipo.
    pub fn read_notice(&self, signature: &str, body: &str, now: i64) -> anyhow::Result<Option<Notice>> {
        verify(&self.keys.webhook_secret, signature, body, now)?;
        let event: Event = serde_json::from_str(body).context("aviso sin el formato esperado")?;
        let checkout = event.data.object;
        let step = match event.kind.as_str() {
            "checkout.session.completed" | "checkout.session.async_payment_succeeded"
                if checkout.payment_status.as_deref() == Some("paid") =>
            {
                PaymentStep::Paid { reference: checkout.payment_intent.unwrap_or_default() }
            }
            "checkout.session.expired" => PaymentStep::Expired,
            _ => return Ok(None),
        };
        Ok(checkout.client_reference_id.map(|code| Notice { event: event.id, code, step }))
    }
}

/// `Stripe-Signature: t=…,v1=…`. Puede traer varias firmas si se está cambiando la clave.
fn verify(secret: &str, header: &str, body: &str, now: i64) -> anyhow::Result<()> {
    let values = |name: &'static str| {
        header.split(',').filter_map(move |part| part.trim().strip_prefix(name)?.strip_prefix('='))
    };
    let time: i64 = values("t").next().and_then(|time| time.parse().ok()).context("firma sin hora")?;
    if (now - time).abs() > TOLERANCE {
        bail!("aviso fuera de hora");
    }
    let signed = format!("{time}.{body}");
    let matches = values("v1").filter_map(|text| hex::decode(text).ok()).any(|signature| {
        Hmac::<Sha256>::new_from_slice(secret.as_bytes())
            .is_ok_and(|mac| mac.chain_update(signed.as_bytes()).verify_slice(&signature).is_ok())
    });
    if matches { Ok(()) } else { bail!("la firma no coincide") }
}

/// Firma un cuerpo como lo haría la pasarela. Lo usan las pruebas.
#[doc(hidden)]
pub fn sign(secret: &str, body: &str, time: i64) -> String {
    let mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map(|mac| mac.chain_update(format!("{time}.{body}")));
    let signature = mac.map(|mac| hex::encode(mac.finalize().into_bytes())).unwrap_or_default();
    format!("t={time},v1={signature}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "clave-de-prueba";

    fn gateway() -> Gateway {
        let keys = StripeKeys { secret: String::new(), webhook_secret: SECRET.into(), api_base: String::new() };
        Gateway::new(keys).expect("pasarela")
    }

    #[test]
    fn a_signed_payment_is_understood() {
        let body = r#"{"id":"evt_1","type":"checkout.session.completed","data":{"object":{"client_reference_id":"ABC","payment_status":"paid","payment_intent":"pi_1"}}}"#;
        let notice = gateway().read_notice(&sign(SECRET, body, 1_000), body, 1_010).expect("firma").expect("aviso");
        assert_eq!(notice.code, "ABC");
        assert_eq!(notice.step, PaymentStep::Paid { reference: "pi_1".into() });
    }

    #[test]
    fn unpaid_or_unknown_events_change_nothing() {
        for body in [
            r#"{"id":"evt_2","type":"checkout.session.completed","data":{"object":{"client_reference_id":"ABC","payment_status":"unpaid"}}}"#,
            r#"{"id":"evt_3","type":"customer.created","data":{"object":{}}}"#,
        ] {
            assert_eq!(gateway().read_notice(&sign(SECRET, body, 1_000), body, 1_000).expect("firma"), None);
        }
    }

    #[test]
    fn forged_or_old_notices_are_rejected() {
        let body = r#"{"id":"evt_1"}"#;
        assert!(gateway().read_notice(&sign("otra", body, 1_000), body, 1_000).is_err());
        assert!(gateway().read_notice(&sign(SECRET, body, 1_000), body, 2_000).is_err());
        assert!(gateway().read_notice(&sign(SECRET, body, 1_000), r#"{"id":"evt_9"}"#, 1_000).is_err());
        assert!(gateway().read_notice("", body, 1_000).is_err());
    }
}
