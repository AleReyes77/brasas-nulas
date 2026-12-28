//! La reserva como archivo de calendario.

use jiff::{ToSpan, tz::TimeZone};

use crate::{domain::calendar::clock, store::Reservation};

/// Un evento con un aviso tres horas antes.
pub fn event(reservation: &Reservation, address: &str, base_url: &str) -> String {
    let zone = TimeZone::get("America/Managua").unwrap_or(TimeZone::UTC);
    let stamp = |minute: i64| {
        let local = reservation.date.at(0, 0, 0, 0).saturating_add(minute.minutes());
        let utc = local.to_zoned(zone.clone()).map(|moment| moment.with_time_zone(TimeZone::UTC));
        utc.map(|moment| moment.strftime("%Y%m%dT%H%M%SZ").to_string()).unwrap_or_default()
    };
    let link = format!("{base_url}/reserva/{}", reservation.code);
    let description = format!(
        "{} a las {}. {}, {} personas. Código {}. {link}",
        reservation.experience,
        clock(reservation.start),
        reservation.zone,
        reservation.party,
        reservation.code
    );
    let lines = [
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//Brasas Nulas//Reservas//ES".to_owned(),
        "METHOD:PUBLISH".to_owned(),
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{}@brasasnulas", reservation.code),
        format!("DTSTAMP:{}", jiff::Timestamp::now().strftime("%Y%m%dT%H%M%SZ")),
        format!("DTSTART:{}", stamp(reservation.start)),
        format!("DTEND:{}", stamp(reservation.end)),
        "SUMMARY:Mesa en Brasas Nulas".to_owned(),
        format!("LOCATION:{}", escape(address)),
        format!("DESCRIPTION:{}", escape(&description)),
        format!("URL:{link}"),
        "BEGIN:VALARM".to_owned(),
        "ACTION:DISPLAY".to_owned(),
        "TRIGGER:-PT3H".to_owned(),
        "DESCRIPTION:Mesa en Brasas Nulas".to_owned(),
        "END:VALARM".to_owned(),
        "END:VEVENT".to_owned(),
        "END:VCALENDAR".to_owned(),
    ];
    lines.iter().map(|line| fold(line) + "\r\n").collect()
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n")
}

/// El formato pide líneas de 75 bytes como máximo, sin partir una letra.
fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    for letter in line.chars() {
        if width + letter.len_utf8() > 74 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(letter);
        width += letter.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_are_folded_without_breaking_letters() {
        let folded = fold(&"ñ".repeat(100));
        assert!(folded.split("\r\n").all(|line| line.len() <= 75));
        assert_eq!(folded.replace("\r\n ", ""), "ñ".repeat(100));
    }

    #[test]
    fn commas_and_line_breaks_are_escaped() {
        assert_eq!(escape("a, b; c\nd"), "a\\, b\\; c\\nd");
    }
}
