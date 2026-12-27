//! Kalenderdaten (proleptisch gregorianisch, Jahre 1 bis 9999) und Dauern.

use std::fmt;

const MAX_YEAR: i64 = 9999;

/// Tage seit dem 1970-01-01.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(i64);

impl Date {
    pub fn new(year: i64, month: i64, day: i64) -> Option<Self> {
        let valid = (1..=MAX_YEAR).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day);
        valid.then(|| Self::from_civil(year, month, day))
    }

    /// Liest genau `YYYY-MM-DD`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let value = crate::text::strip(raw);
        parse_iso(value).ok_or_else(|| format!("invalid ISO date '{value}' (expected YYYY-MM-DD)"))
    }

    // Algorithmus „days_from_civil“ von Howard Hinnant; das Jahr beginnt dabei im März.
    fn from_civil(year: i64, month: i64, day: i64) -> Self {
        let y = if month <= 2 { year - 1 } else { year };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Self(era * 146_097 + doe - 719_468)
    }

    /// Jahr, Monat und Tag.
    pub fn civil(self) -> (i64, i64, i64) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        (year, month, doy - (153 * mp + 2) / 5 + 1)
    }

    pub fn plus_days(self, days: i64) -> Self {
        Self(self.0 + days)
    }

    pub fn days_since(self, other: Self) -> i64 {
        self.0 - other.0
    }

    pub fn first_of_month(self) -> Self {
        let (year, month, _) = self.civil();
        Self::from_civil(year, month, 1)
    }

    pub fn first_of_next_month(self) -> Self {
        // Der 1. plus 31 Tage liegt immer im Folgemonat.
        self.first_of_month().plus_days(31).first_of_month()
    }

    /// ISO-8601-Kalenderwoche.
    pub fn iso_week(self) -> i64 {
        // Der Donnerstag der Woche bestimmt das Jahr. 1970-01-01 war ein Donnerstag.
        let weekday = (self.0 + 3).rem_euclid(7);
        let thursday = self.plus_days(3 - weekday);
        let january_first = Self::from_civil(thursday.civil().0, 1, 1);
        thursday.days_since(january_first) / 7 + 1
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.civil();
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

fn parse_iso(value: &str) -> Option<Date> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let number = |range: std::ops::Range<usize>| {
        bytes[range].iter().try_fold(0_i64, |sum, byte| {
            byte.is_ascii_digit()
                .then(|| sum * 10 + i64::from(byte - b'0'))
        })
    };
    Date::new(number(0..4)?, number(5..7)?, number(8..10)?)
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Day,
    Week,
    Month,
}

/// Dauer in Kalendertagen, Wochen oder Kalendermonaten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duration {
    amount: i64,
    unit: Unit,
}

impl Duration {
    /// Liest z. B. `0d`, `10d`, `2w` oder `3m`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let value = crate::text::strip(raw);
        let error = || format!("invalid duration '{value}' (allowed: <n>d, <n>w, <n>m)");
        let digits = value.bytes().take_while(u8::is_ascii_digit).count();
        let (amount, unit) = value.split_at(digits);
        let unit = match crate::text::strip(unit) {
            "d" | "D" => Unit::Day,
            "w" | "W" => Unit::Week,
            "m" | "M" => Unit::Month,
            _ => return Err(error()),
        };
        let amount = amount.parse().map_err(|_| error())?;
        Ok(Self { amount, unit })
    }

    pub fn is_zero(self) -> bool {
        self.amount == 0
    }

    /// Ende ab `start`; bei Monaten höchstens der letzte Tag des Zielmonats.
    pub fn end_from(self, start: Date) -> Result<Date, String> {
        self.checked_end(start)
            .ok_or_else(|| format!("{start} plus {self} is after the year {MAX_YEAR}"))
    }

    fn checked_end(self, start: Date) -> Option<Date> {
        let days = match self.unit {
            Unit::Day => self.amount,
            Unit::Week => self.amount.checked_mul(7)?,
            Unit::Month => {
                let (year, month, day) = start.civil();
                let months = (year * 12 + month - 1).checked_add(self.amount)?;
                let (year, month) = (months / 12, months % 12 + 1);
                return Date::new(year, month, day.min(days_in_month(year, month)));
            }
        };
        let end = Date(start.0.checked_add(days)?);
        (end <= Date::from_civil(MAX_YEAR, 12, 31)).then_some(end)
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit = match self.unit {
            Unit::Day => 'd',
            Unit::Week => 'w',
            Unit::Month => 'm',
        };
        write!(f, "{}{unit}", self.amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(start: &str, duration: &str) -> Result<String, String> {
        Ok(Duration::parse(duration)?
            .end_from(Date::parse(start)?)?
            .to_string())
    }

    #[test]
    fn addiert_tage_wochen_und_monate() {
        for (start, duration, expected) in [
            ("2026-01-10", "5d", "2026-01-15"),
            ("2026-01-10", "2 W", "2026-01-24"),
            ("2026-01-31", "1m", "2026-02-28"),
            ("2024-01-31", "1m", "2024-02-29"),
            ("2026-11-15", "3m", "2027-02-15"),
            ("2026-12-31", "12m", "2027-12-31"),
        ] {
            assert_eq!(end(start, duration).as_deref(), Ok(expected));
        }
    }

    #[test]
    fn lehnt_ungueltige_angaben_ab() {
        for raw in [
            "2026-13-01",
            "2026-02-29",
            "0000-01-01",
            "20260101",
            "2026-1-01",
            "+026-01-01",
            "",
        ] {
            assert!(Date::parse(raw).is_err(), "{raw}");
        }
        for raw in ["", "d", "2", "2y", "-1d", "1.5d", "99999999999999999999d"] {
            assert!(Duration::parse(raw).is_err(), "{raw}");
        }
        for raw in [
            "1d",
            "1w",
            "1m",
            "9223372036854775807w",
            "9223372036854775807m",
        ] {
            assert!(end("9999-12-31", raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn umrechnung_ist_ueber_den_ganzen_bereich_umkehrbar() {
        let mut date = Date::from_civil(1, 1, 1);
        let last = Date::from_civil(MAX_YEAR, 12, 31);
        let mut previous = (0, 12, 31);
        while date <= last {
            let civil = date.civil();
            assert!(civil > previous);
            assert_eq!(Date::new(civil.0, civil.1, civil.2), Some(date));
            previous = civil;
            date = date.plus_days(1);
        }
        assert_eq!(previous, (MAX_YEAR, 12, 31));
    }

    #[test]
    fn iso_wochen_am_jahreswechsel() {
        for (date, week) in [
            ("2020-12-31", 53),
            ("2021-01-03", 53),
            ("2021-01-04", 1),
            ("2024-12-30", 1),
            ("2026-12-27", 52),
        ] {
            assert_eq!(Date::parse(date).map(Date::iso_week), Ok(week), "{date}");
        }
    }
}
