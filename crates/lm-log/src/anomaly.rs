//! Deterministische Zeitfenster-Ausreißer-Erkennung (Modified Z-Score mit Z-Score-Fallback).

use serde::Serialize;
use std::collections::BTreeMap;

/// Standardgröße eines Zeitfensters in Sekunden (1 Minute).
pub const DEFAULT_BUCKET_SECS: u64 = 60;
const MIN_BUCKETS: usize = 5;
const MIN_SPIKE_COUNT: usize = 3;
const SCORE_THRESHOLD: f64 = 2.5;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Ein auffälliger Anstieg schwerer Log-Meldungen (`fatal`, `error`, `warning`) in einem Zeitfenster.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Anomaly {
    pub bucket: String,
    pub count: usize,
    pub baseline: f64,
    pub score: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Format {
    Iso,
    Syslog,
}

/// Sammelt Zeitstempel in festen Zeitfenstern und zählt schwere Einträge je Fenster.
pub struct Collector {
    bucket_secs: i64,
    buckets: BTreeMap<(Format, i64), usize>,
}

impl Collector {
    pub fn new(bucket_secs: u64) -> Self {
        let secs = i64::try_from(bucket_secs.max(1)).unwrap_or(60);
        Self {
            bucket_secs: secs,
            buckets: BTreeMap::new(),
        }
    }

    /// Nimmt einen Zeitstempel-Treffer auf; bei `severe == true` wird der Fehlerzähler erhöht.
    pub fn record(&mut self, timestamp: &str, severe: bool) {
        let Some((format, secs)) = parse_timestamp(timestamp) else {
            return;
        };
        let floored = secs.div_euclid(self.bucket_secs) * self.bucket_secs;
        let entry = self.buckets.entry((format, floored)).or_insert(0);
        if severe {
            *entry += 1;
        }
    }

    /// Erkennt Ausreißer-Fenster per Modified Z-Score (Median/MAD), mit Fallback auf
    /// klassischen Z-Score (Mittelwert/Standardabweichung), wenn `MAD == 0`.
    pub fn detect(&self) -> Vec<Anomaly> {
        if self.buckets.len() < MIN_BUCKETS {
            return Vec::new();
        }
        let values: Vec<f64> = self.buckets.values().map(|&c| c as f64).collect();
        let med = median(&values);
        let deviations: Vec<f64> = values.iter().map(|&v| (v - med).abs()).collect();
        let mad = median(&deviations);

        let (baseline, score_fn): (f64, Box<dyn Fn(f64) -> f64>) = if mad > 0.0 {
            (med, Box::new(move |x| 0.6745 * (x - med) / mad))
        } else {
            let mean = values.iter().sum::<f64>() / values.len() as f64;
            let variance =
                values.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
            let stddev = variance.sqrt();
            if stddev <= 0.0 {
                return Vec::new();
            }
            (mean, Box::new(move |x| (x - mean) / stddev))
        };

        let mut anomalies: Vec<Anomaly> = self
            .buckets
            .iter()
            .filter_map(|(&(format, start), &count)| {
                if count < MIN_SPIKE_COUNT {
                    return None;
                }
                let score = score_fn(count as f64);
                if score < SCORE_THRESHOLD {
                    return None;
                }
                Some(Anomaly {
                    bucket: format_bucket(format, start),
                    count,
                    baseline: round2(baseline),
                    score: round2(score),
                })
            })
            .collect();

        anomalies.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.bucket.cmp(&b.bucket))
        });
        anomalies
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        (sorted[mid - 1] + sorted[mid]) / 2.0
    } else {
        sorted[mid]
    }
}

fn parse_timestamp(text: &str) -> Option<(Format, i64)> {
    if let Some(secs) = parse_iso(text) {
        return Some((Format::Iso, secs));
    }
    parse_syslog(text).map(|secs| (Format::Syslog, secs))
}

fn parse_iso(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    if !(bytes[4] == b'-' || bytes[4] == b'/')
        || bytes[7] != bytes[4]
        || !(bytes[10] == b'T' || bytes[10] == b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year: i64 = text[0..4].parse().ok()?;
    let month: u32 = text[5..7].parse().ok()?;
    let day: u32 = text[8..10].parse().ok()?;
    let hour: u32 = text[11..13].parse().ok()?;
    let minute: u32 = text[14..16].parse().ok()?;
    let second: u32 = text[17..19].parse().ok()?;
    to_unix_secs(year, month, day, hour, minute, second)
}

fn parse_syslog(text: &str) -> Option<i64> {
    let mut parts = text.split_whitespace();
    let month_name = parts.next()?;
    let month = u32::try_from(MONTHS.iter().position(|&m| m == month_name)? + 1).ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    let time = parts.next()?;
    let mut hms = time.split(':');
    let hour: u32 = hms.next()?.parse().ok()?;
    let minute: u32 = hms.next()?.parse().ok()?;
    let second: u32 = hms.next()?.parse().ok()?;
    if hms.next().is_some() {
        return None;
    }
    // Referenzjahr ohne Schalttag für reine Intra-Log-Abstände.
    to_unix_secs(2001, month, day, hour, minute, second)
}

fn to_unix_secs(
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> Option<i64> {
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let days = days_from_civil(year, month, day);
    // Rückrechnung fängt ungültige Tage wie den 31. Februar ab.
    if civil_from_days(days) != (year, month, day) {
        return None;
    }
    Some(days * 86_400 + i64::from(hour) * 3_600 + i64::from(minute) * 60 + i64::from(second))
}

fn format_bucket(format: Format, secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;
    let (year, month, day) = civil_from_days(days);
    match format {
        Format::Iso => format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}"),
        Format::Syslog => {
            let name = MONTHS
                .get(usize::try_from(month.saturating_sub(1)).unwrap_or(0))
                .copied()
                .unwrap_or("Jan");
            format!("{name} {day:02} {hour:02}:{minute:02}:{second:02}")
        }
    }
}

/// Kalender-Umrechnung nach Howard Hinnant (Tage seit 1970-01-01).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + i64::from(m <= 2);
    (
        year,
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_iso_and_syslog_timestamps() {
        let mut c = Collector::new(60);
        for m in 0..5 {
            c.record(&format!("2026-12-28T10:0{m}:15Z"), true);
        }
        assert_eq!(c.buckets.len(), 5);
        assert!(parse_timestamp("2026-12-28 10:05:59").is_some());
        assert!(parse_timestamp("Dec 28 10:05:59").is_some());
        assert!(parse_timestamp("2026-02-31T10:00:00Z").is_none());
        assert!(parse_timestamp("no timestamp").is_none());
    }

    #[test]
    fn detects_spike_with_modified_z_score_and_z_score_fallback() {
        // Fall 1: MAD > 0 (abwechselnd 1 und 2 Fehler, dann Spike mit 25).
        let mut mad_case = Collector::new(60);
        for (minute, count) in [(0, 1), (1, 2), (2, 1), (3, 2), (4, 1), (5, 25)] {
            for _ in 0..count {
                mad_case.record(&format!("2026-12-28T10:{minute:02}:10Z"), true);
            }
        }
        let anomalies = mad_case.detect();
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].bucket, "2026-12-28T10:05:00");
        assert_eq!(anomalies[0].count, 25);
        assert!(anomalies[0].score >= 2.5);

        // Fall 2: MAD == 0 (8 Minuten nur INFO, 1 Minute 20 Fehler) -> Z-Score-Fallback.
        let mut z_case = Collector::new(60);
        for minute in 0..8 {
            z_case.record(&format!("2026-12-28T11:{minute:02}:05Z"), false);
        }
        for _ in 0..20 {
            z_case.record("2026-12-28T11:08:30Z", true);
        }
        let anomalies = z_case.detect();
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].bucket, "2026-12-28T11:08:00");
        assert_eq!(anomalies[0].count, 20);
    }

    #[test]
    fn returns_empty_when_uniform_info_only_or_too_few_buckets() {
        let mut uniform = Collector::new(60);
        for minute in 0..6 {
            for _ in 0..4 {
                uniform.record(&format!("2026-12-28T12:{minute:02}:00Z"), true);
            }
        }
        assert!(uniform.detect().is_empty());

        let mut info_only = Collector::new(60);
        for minute in 0..6 {
            info_only.record(&format!("2026-12-28T12:{minute:02}:00Z"), false);
        }
        assert!(info_only.detect().is_empty());

        let mut too_few = Collector::new(60);
        for minute in 0..4 {
            too_few.record(&format!("2026-12-28T12:{minute:02}:00Z"), true);
        }
        for _ in 0..20 {
            too_few.record("2026-12-28T12:03:10Z", true);
        }
        assert!(too_few.detect().is_empty());
    }
}
