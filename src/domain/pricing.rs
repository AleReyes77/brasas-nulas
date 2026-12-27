//! Cuánto cuesta una reserva: experiencia, hamburguesas apartadas, temporada y cupón.

use jiff::civil::Date;
use serde::Serialize;

use super::{calendar::on_weekday, money::percent_of};

#[derive(Debug, Clone, Serialize)]
pub struct Season {
    pub name: String,
    pub note: String,
    pub starts_on: Date,
    pub ends_on: Date,
    pub weekdays: String,
    pub percent: i64,
}

impl Season {
    pub fn covers(&self, date: Date) -> bool {
        (self.starts_on..=self.ends_on).contains(&date) && on_weekday(&self.weekdays, date)
    }

    /// Precio de temporada, redondeado al centavo.
    pub fn adjust(&self, cents: i64) -> i64 {
        cents + percent_of(cents, self.percent)
    }
}

/// Si dos temporadas se cruzan, manda la que empezó más tarde: suele ser la excepción.
pub fn season_on(seasons: &[Season], date: Date) -> Option<&Season> {
    seasons.iter().filter(|season| season.covers(date)).max_by_key(|season| season.starts_on)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discount {
    Percent(i64),
    Amount(i64),
}

#[derive(Debug, Clone)]
pub struct Coupon {
    pub id: i64,
    pub code: String,
    pub description: String,
    pub discount: Discount,
    pub min_total: i64,
    pub starts_on: Date,
    pub ends_on: Date,
    pub max_uses: i64,
    pub uses: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CouponError {
    #[error("Ese cupón no existe o ya venció.")]
    Unknown,
    #[error("Ese cupón ya se usó todas las veces posibles.")]
    UsedUp,
    #[error("Ese cupón vale a partir de {}.", super::money::dollars(*.0))]
    BelowMinimum(i64),
}

impl Coupon {
    /// Cuánto descuenta. Nunca más que el total.
    pub fn discount(&self, subtotal: i64, today: Date) -> Result<i64, CouponError> {
        if !(self.starts_on..=self.ends_on).contains(&today) {
            return Err(CouponError::Unknown);
        }
        if self.max_uses > 0 && self.uses >= self.max_uses {
            return Err(CouponError::UsedUp);
        }
        if subtotal < self.min_total {
            return Err(CouponError::BelowMinimum(self.min_total));
        }
        let amount = match self.discount {
            Discount::Percent(percent) => percent_of(subtotal, percent),
            Discount::Amount(cents) => cents,
        };
        Ok(amount.clamp(0, subtotal))
    }
}

/// Una línea del resumen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub name: String,
    pub quantity: i64,
    pub unit_cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Quote {
    pub lines: Vec<Line>,
    pub season: String,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub total_cents: i64,
}

/// Suma las líneas, ya con precio de temporada, y aplica el cupón.
pub fn quote(
    lines: Vec<Line>,
    season: Option<&Season>,
    coupon: Option<&Coupon>,
    today: Date,
) -> Result<Quote, CouponError> {
    let lines: Vec<Line> = lines
        .into_iter()
        .filter(|line| line.quantity > 0 && line.unit_cents > 0)
        .map(|line| Line {
            unit_cents: season.map_or(line.unit_cents, |season| season.adjust(line.unit_cents)),
            ..line
        })
        .collect();
    let subtotal = lines.iter().map(|line| line.unit_cents * line.quantity).sum();
    let discount = coupon.map_or(Ok(0), |coupon| coupon.discount(subtotal, today))?;
    Ok(Quote {
        lines,
        season: season.map(|season| season.name.clone()).unwrap_or_default(),
        subtotal_cents: subtotal,
        discount_cents: discount,
        total_cents: subtotal - discount,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn season(name: &str, from: Date, to: Date, weekdays: &str, percent: i64) -> Season {
        Season {
            name: name.into(),
            note: String::new(),
            starts_on: from,
            ends_on: to,
            weekdays: weekdays.into(),
            percent,
        }
    }

    fn coupon(discount: Discount) -> Coupon {
        Coupon {
            id: 1,
            code: "CAPA9".into(),
            description: String::new(),
            discount,
            min_total: 0,
            starts_on: date(2027, 1, 1),
            ends_on: date(2027, 1, 31),
            max_uses: 2,
            uses: 0,
        }
    }

    #[test]
    fn the_most_recent_season_wins() {
        let year = season("Año", date(2027, 1, 1), date(2027, 12, 31), "1234567", 0);
        let party = season("Fiestas", date(2027, 12, 15), date(2027, 12, 31), "1234567", 10);
        let all = [party, year];
        assert_eq!(season_on(&all, date(2027, 12, 20)).map(|s| s.name.as_str()), Some("Fiestas"));
        assert_eq!(season_on(&all, date(2027, 6, 1)).map(|s| s.name.as_str()), Some("Año"));
        assert!(season_on(&all, date(2028, 1, 1)).is_none());
    }

    #[test]
    fn seasons_can_apply_to_some_days_only() {
        let slow = season("Brasa lenta", date(2027, 1, 7), date(2027, 12, 14), "234", -10);
        assert!(slow.covers(date(2027, 1, 12)));
        assert!(!slow.covers(date(2027, 1, 15)));
        assert_eq!(slow.adjust(16_50), 14_85);
    }

    #[test]
    fn a_quote_adds_up() {
        let party = season("Fiestas", date(2027, 1, 1), date(2027, 1, 6), "1234567", 10);
        let lines = vec![
            Line { name: "Barra".into(), quantity: 2, unit_cents: 38_00 },
            Line { name: "La Nueve".into(), quantity: 1, unit_cents: 16_50 },
            Line { name: "Mesa".into(), quantity: 2, unit_cents: 0 },
        ];
        let result =
            quote(lines, Some(&party), Some(&coupon(Discount::Percent(9))), date(2027, 1, 3)).expect("cotización");
        assert_eq!(result.lines.len(), 2, "lo que no cuesta no aparece");
        assert_eq!(result.subtotal_cents, 41_80 * 2 + 18_15);
        assert_eq!(result.discount_cents, 916);
        assert_eq!(result.total_cents, result.subtotal_cents - result.discount_cents);
    }

    #[test]
    fn coupons_have_limits() {
        let today = date(2027, 1, 10);
        let fixed = coupon(Discount::Amount(5_00));
        assert_eq!(fixed.discount(3_00, today), Ok(3_00), "nunca descuenta más que el total");
        assert_eq!(fixed.discount(30_00, date(2027, 2, 1)), Err(CouponError::Unknown));
        assert_eq!(Coupon { uses: 2, ..fixed.clone() }.discount(30_00, today), Err(CouponError::UsedUp));
        assert_eq!(Coupon { min_total: 40_00, ..fixed }.discount(30_00, today), Err(CouponError::BelowMinimum(40_00)));
    }
}
