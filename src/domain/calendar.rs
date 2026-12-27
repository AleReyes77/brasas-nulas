//! Días, horarios y cupo.

use jiff::{ToSpan, Zoned, civil::Date, tz::TimeZone};

/// Se puede reservar desde hoy hasta dentro de dos meses.
pub const DAYS_AHEAD: i32 = 60;
/// Cada cuánto se puede empezar una mesa.
pub const STEP: i64 = 30;
/// Margen mínimo entre reservar y llegar.
pub const NOTICE: i64 = 45;
/// Hasta cuántas horas antes se cancela sin costo.
pub const FREE_CANCEL_HOURS: i64 = 24;

const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];
const DAYS: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];

/// La hora de la casa. Nicaragua no cambia de horario durante el año.
pub fn now() -> Zoned {
    let zone = TimeZone::get("America/Managua").unwrap_or_else(|_| TimeZone::fixed(jiff::tz::offset(-6)));
    jiff::Timestamp::now().to_zoned(zone)
}

/// 1 lunes … 7 domingo.
pub fn weekday(date: Date) -> i8 {
    date.weekday().to_monday_one_offset()
}

/// Si el día está en una lista como `4567`.
pub fn on_weekday(list: &str, date: Date) -> bool {
    list.contains(char::from(b'0' + weekday(date).unsigned_abs()))
}

/// Apertura y cierre en minutos. Los lunes se descansa.
pub fn opening(date: Date) -> Option<(i64, i64)> {
    match weekday(date) {
        1 => None,
        5 | 6 => Some((12 * 60, 24 * 60)),
        7 => Some((12 * 60, 21 * 60)),
        _ => Some((12 * 60, 22 * 60)),
    }
}

/// Horas de inicio posibles para algo que dura `minutes` dentro de la ventana dada.
pub fn starts(date: Date, minutes: i64, from: i64, to: i64, now: &Zoned) -> Vec<i64> {
    let Some((open, close)) = opening(date) else { return Vec::new() };
    let earliest = if date == now.date() { minute_of_day(now) + NOTICE } else { 0 };
    (open..=close - minutes)
        .step_by(usize::try_from(STEP).unwrap_or(30))
        .filter(|start| (from..=to).contains(start) && *start >= earliest)
        .collect()
}

pub fn minute_of_day(now: &Zoned) -> i64 {
    i64::from(now.hour()) * 60 + i64::from(now.minute())
}

/// Si la fecha entra en el periodo en que se aceptan reservas.
pub fn is_bookable(date: Date, today: Date) -> bool {
    date >= today && last_day(today).is_some_and(|last| date <= last)
}

pub fn last_day(today: Date) -> Option<Date> {
    today.checked_add(DAYS_AHEAD.days()).ok()
}

/// Una mesa ocupada: desde, hasta y cuántas personas.
pub type Busy = (i64, i64, i64);

/// Personas sentadas a la vez en el momento más lleno entre `start` y `end`.
pub fn peak(busy: &[Busy], start: i64, end: i64) -> i64 {
    let overlapping: Vec<_> = busy.iter().filter(|(from, to, _)| *from < end && *to > start).collect();
    // El máximo siempre coincide con la llegada de alguien.
    let moments = overlapping.iter().map(|(from, _, _)| (*from).max(start)).chain([start]);
    moments
        .map(|at| overlapping.iter().filter(|(from, to, _)| *from <= at && *to > at).map(|(_, _, party)| party).sum())
        .max()
        .unwrap_or(0)
}

/// `19:30`. Lo que pasa de medianoche vuelve a empezar.
pub fn clock(minute: i64) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}

/// `19:30` a minutos.
pub fn parse_clock(value: &str) -> Option<i64> {
    let (hour, minute) = value.split_once(':')?;
    let (hour, minute): (i64, i64) = (hour.parse().ok()?, minute.parse().ok()?);
    ((0..=24).contains(&hour) && (0..60).contains(&minute)).then_some(hour * 60 + minute)
}

/// `jueves 7 de enero`.
pub fn long_date(date: Date) -> String {
    let day = DAYS[usize::from(date.weekday().to_monday_zero_offset().unsigned_abs())];
    format!("{day} {} de {}", date.day(), month_name(date))
}

pub fn month_name(date: Date) -> &'static str {
    MONTHS[usize::from(date.month().unsigned_abs()) - 1]
}

/// Si todavía se puede cancelar sin costo.
pub fn free_cancel(date: Date, start: i64, now: &Zoned) -> bool {
    let days = i64::from(now.date().until(date).map_or(0, |span| span.get_days()));
    days * 24 * 60 + start - minute_of_day(now) >= FREE_CANCEL_HOURS * 60
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn at(day: Date, hour: i8, minute: i8) -> Zoned {
        day.at(hour, minute, 0, 0).to_zoned(TimeZone::UTC).expect("fecha")
    }

    #[test]
    fn mondays_are_closed_and_long_tables_start_earlier() {
        let now = at(date(2027, 1, 5), 9, 0);
        assert!(starts(date(2027, 1, 11), 90, 0, 1440, &now).is_empty());
        let thursday = starts(date(2027, 1, 7), 90, 0, 1440, &now);
        assert_eq!((thursday.first(), thursday.last()), (Some(&720), Some(&1230)));
        let tasting = starts(date(2027, 1, 8), 150, 1110, 1260, &now);
        assert_eq!((tasting.first(), tasting.last()), (Some(&1110), Some(&1260)));
    }

    #[test]
    fn today_needs_some_notice() {
        let today = date(2027, 1, 7);
        assert_eq!(starts(today, 90, 0, 1440, &at(today, 18, 20)).first(), Some(&1170));
        assert!(starts(today, 90, 0, 1440, &at(today, 21, 0)).is_empty());
    }

    #[test]
    fn the_peak_counts_only_people_seated_at_the_same_time() {
        // Dos mesas seguidas nunca coinciden: no se suman.
        let busy = [(720, 810, 4), (810, 900, 6), (780, 870, 2)];
        assert_eq!(peak(&busy, 720, 900), 8);
        assert_eq!(peak(&busy, 870, 960), 6);
        assert_eq!(peak(&busy, 900, 990), 0);
        assert_eq!(peak(&[], 720, 810), 0);
    }

    #[test]
    fn the_booking_window_has_two_ends() {
        let today = date(2027, 1, 7);
        assert!(is_bookable(today, today));
        assert!(is_bookable(date(2027, 3, 8), today));
        assert!(!is_bookable(date(2027, 3, 9), today));
        assert!(!is_bookable(date(2027, 1, 6), today));
    }

    #[test]
    fn free_cancel_ends_a_day_before() {
        let day = date(2027, 1, 8);
        assert!(free_cancel(day, 1140, &at(date(2027, 1, 7), 19, 0)));
        assert!(!free_cancel(day, 1140, &at(date(2027, 1, 7), 19, 1)));
        assert!(free_cancel(date(2027, 2, 1), 720, &at(date(2027, 1, 31), 11, 0)));
    }

    #[test]
    fn dates_and_hours_read_naturally() {
        assert_eq!(long_date(date(2027, 1, 7)), "jueves 7 de enero");
        assert_eq!(clock(1470), "00:30");
        assert_eq!(parse_clock("19:30"), Some(1170));
        assert_eq!(parse_clock("25:00"), None);
        assert!(on_weekday("456", date(2027, 1, 7)));
        assert!(!on_weekday("456", date(2027, 1, 10)));
    }
}
