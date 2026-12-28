//! Deterministische Prüfung von Zahlen in Modellberichten gegen die übergebenen Quelldaten.

use crate::language::Language;
use serde_json::Value;
use std::collections::HashSet;

/// Ergebnis der Zahlenprüfung eines Berichts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NumberCheck {
    /// Zahlen aus dem Bericht (in Reihenfolge des ersten Auftretens, dedupliziert),
    /// die in keiner der übergebenen Quellen belegt sind.
    pub unverified: Vec<String>,
}

impl NumberCheck {
    /// Fertige englische Warnmeldung, falls unbelegte Zahlen gefunden wurden.
    #[must_use]
    pub fn warning(&self) -> Option<String> {
        warning(&self.unverified)
    }
}

/// Formatiert eine englische Warnmeldung für unbelegte Zahlen.
#[must_use]
pub fn warning(unverified: &[String]) -> Option<String> {
    if unverified.is_empty() {
        return None;
    }
    Some(format!(
        "report mentions numbers not found in the input data: {}",
        unverified.join(", ")
    ))
}

/// Prüft, ob alle im `report` genannten Zahlen in `sources` vorkommen.
///
/// Listenpräfixe am Zeilenanfang (`1. `, `2) `, `#1 `) werden nicht als Faktenzahlen
/// gewertet. Die Normalisierung berücksichtigt Punkt und Komma passend zu `language`.
#[must_use]
pub fn check_numbers(report: &str, sources: &[&str], language: Language) -> NumberCheck {
    let mut allowed: HashSet<String> = HashSet::new();
    for source in sources {
        collect_source_numbers(source, language, &mut allowed);
    }

    let mut unverified = Vec::new();
    let mut seen = HashSet::new();
    for raw in extract_raw_numbers(report, true) {
        let forms = canonical_forms(&raw, language);
        let matched = allowed.contains(&raw) || forms.iter().any(|form| allowed.contains(form));
        if !matched && seen.insert(raw.clone()) {
            unverified.push(raw);
        }
    }

    NumberCheck { unverified }
}

/// Liest erlaubte Zahlen aus einer Quelle. JSON-Zeilen (wie die Zeilen aus `lm-db`)
/// werden strukturiert zerlegt, damit Array-Kommas (`[100,200]`) niemals Zahlen verbinden.
fn collect_source_numbers(source: &str, language: Language, allowed: &mut HashSet<String>) {
    for line in source.lines() {
        let trimmed = line.trim();
        if (trimmed.starts_with('[') || trimmed.starts_with('{'))
            && let Ok(value) = serde_json::from_str::<Value>(trimmed)
        {
            collect_json_numbers(&value, language, allowed);
            continue;
        }
        insert_text_numbers(line, language, allowed);
    }
}

fn collect_json_numbers(value: &Value, language: Language, allowed: &mut HashSet<String>) {
    match value {
        Value::Number(number) => {
            let raw = number.to_string();
            for form in canonical_forms(&raw, Language::En) {
                allowed.insert(form);
            }
            allowed.insert(raw);
        }
        Value::String(text) => insert_text_numbers(text, language, allowed),
        Value::Array(items) => {
            for item in items {
                collect_json_numbers(item, language, allowed);
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                collect_json_numbers(item, language, allowed);
            }
        }
        Value::Null | Value::Bool(_) => {}
    }
}

fn insert_text_numbers(text: &str, language: Language, allowed: &mut HashSet<String>) {
    let mut raw_numbers = Vec::new();
    scan_line(text, &mut raw_numbers);
    for raw in raw_numbers {
        for form in canonical_forms(&raw, Language::En) {
            allowed.insert(form);
        }
        for form in canonical_forms(&raw, language) {
            allowed.insert(form);
        }
        allowed.insert(raw);
    }
}

/// Extrahiert rohe Zahlen-Tokens aus einem Text.
///
/// Bei `strip_list_markers == true` werden reine Aufzählungspräfixe am Zeilenanfang
/// (`1. `, `2) `, `#1 `) übersprungen.
fn extract_raw_numbers(text: &str, strip_list_markers: bool) -> Vec<String> {
    let mut numbers = Vec::new();
    for line in text.lines() {
        let slice = if strip_list_markers {
            strip_leading_list_marker(line)
        } else {
            line
        };
        scan_line(slice, &mut numbers);
    }
    numbers
}

/// Entfernt führende Listenmarker wie `1. `, `2) `, `- 1. `, `#3 ` am Zeilenanfang.
fn strip_leading_list_marker(line: &str) -> &str {
    let mut rest = line.trim_start();
    if let Some(after_bullet) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
        rest = after_bullet.trim_start();
    }
    if let Some(after_hash) = rest.strip_prefix('#') {
        let digits = after_hash.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            let tail = &after_hash[digits..];
            if tail.starts_with(char::is_whitespace) || tail.starts_with(':') {
                return tail.trim_start_matches([':', ' ', '\t']);
            }
        }
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let tail = &rest[digits..];
        if let Some(after_punct) = tail.strip_prefix('.').or_else(|| tail.strip_prefix(')'))
            && after_punct.starts_with(char::is_whitespace)
        {
            return after_punct.trim_start();
        }
    }
    line
}

/// Liest alle Zahlen-Spannen einer Zeile aus (ohne Regex, rein linear).
fn scan_line(line: &str, out: &mut Vec<String>) {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let is_negative = bytes[i] == b'-'
            && i + 1 < len
            && bytes[i + 1].is_ascii_digit()
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric());
        if !bytes[i].is_ascii_digit() && !is_negative {
            i += 1;
            continue;
        }
        let start = i;
        if is_negative {
            i += 1;
        }
        while i < len {
            let is_sep = (bytes[i] == b'.' || bytes[i] == b',')
                && i + 1 < len
                && bytes[i + 1].is_ascii_digit();
            if bytes[i].is_ascii_digit() || is_sep {
                i += 1;
            } else {
                break;
            }
        }
        let token = &line[start..i];
        // Hex-Literale wie `0x1f` nicht als Dezimalzahl `0` erfassen.
        if token == "0" && i < len && (bytes[i] == b'x' || bytes[i] == b'X') {
            i += 1;
            while i < len && bytes[i].is_ascii_hexdigit() {
                i += 1;
            }
            continue;
        }
        out.push(token.to_owned());
    }
}

/// Erzeugt kanonische Zahlenformen (Punkt als Dezimaltrenner, ohne Tausenderzeichen
/// und ohne überflüssige Nullen) passend zur Sprache.
fn canonical_forms(raw: &str, language: Language) -> Vec<String> {
    let (negative, unsigned) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    let dots = unsigned.bytes().filter(|&b| b == b'.').count();
    let commas = unsigned.bytes().filter(|&b| b == b',').count();

    let mut forms = Vec::new();
    match (dots, commas) {
        (0, 0) => {
            forms.push(normalize_decimal(negative, unsigned));
        }
        (d, c) if d > 0 && c > 0 => {
            // Beide Trennzeichen vorhanden: das letzte ist der Dezimaltrenner.
            let last_dot = unsigned.rfind('.');
            let last_comma = unsigned.rfind(',');
            if last_comma > last_dot {
                if has_valid_thousands(unsigned, '.', ',') {
                    let cleaned = unsigned.replace('.', "").replace(',', ".");
                    forms.push(normalize_decimal(negative, &cleaned));
                }
            } else if has_valid_thousands(unsigned, ',', '.') {
                let cleaned = unsigned.replace(',', "");
                forms.push(normalize_decimal(negative, &cleaned));
            }
        }
        (1, 0) => {
            let decimal = normalize_decimal(negative, unsigned);
            if language == Language::De && is_thousands_only(unsigned, '.') {
                // Im Deutschen kann `1.234` Tausender-Format oder wörtlich übernommenes JSON sein.
                let thousands = normalize_decimal(negative, &unsigned.replace('.', ""));
                forms.push(thousands);
            }
            forms.push(decimal);
        }
        (0, 1) => {
            let as_decimal = normalize_decimal(negative, &unsigned.replace(',', "."));
            if language == Language::En && is_thousands_only(unsigned, ',') {
                let thousands = normalize_decimal(negative, &unsigned.replace(',', ""));
                forms.push(thousands);
            }
            forms.push(as_decimal);
        }
        (_, 0) => {
            // Mehrere Punkte: entweder deutsche Tausendergruppen (`1.234.567`) oder IP/Version.
            if language == Language::De && is_thousands_only(unsigned, '.') {
                forms.push(normalize_decimal(negative, &unsigned.replace('.', "")));
            } else {
                forms.push(raw.to_owned());
            }
        }
        (0, _) => {
            if is_thousands_only(unsigned, ',') {
                forms.push(normalize_decimal(negative, &unsigned.replace(',', "")));
            } else {
                forms.push(raw.to_owned());
            }
        }
        _ => {}
    }

    if forms.is_empty() {
        forms.push(raw.to_owned());
    }
    forms
}

/// Prüft, ob alle Gruppen nach dem ersten Tausendertrenner exakt drei Ziffern haben.
fn is_thousands_only(unsigned: &str, sep: char) -> bool {
    let mut parts = unsigned.split(sep);
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty() || first.len() > 3 || !first.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut count = 0;
    for part in parts {
        if part.len() != 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }
    count > 0
}

/// Prüft Tausendergruppen im ganzzahligen Teil vor `decimal_sep`.
fn has_valid_thousands(unsigned: &str, thousands_sep: char, decimal_sep: char) -> bool {
    let Some((int_part, frac_part)) = unsigned.split_once(decimal_sep) else {
        return false;
    };
    !frac_part.is_empty()
        && frac_part.bytes().all(|b| b.is_ascii_digit())
        && is_thousands_only(int_part, thousands_sep)
}

/// Entfernt führende Nullen, überflüssige Nachkomma-Nullen und `-0`.
fn normalize_decimal(negative: bool, unsigned: &str) -> String {
    let (int_part, frac_part) = match unsigned.split_once('.') {
        Some((int_part, frac_part)) => (int_part, Some(frac_part)),
        None => (unsigned, None),
    };
    let int_trimmed = int_part.trim_start_matches('0');
    let int_clean = if int_trimmed.is_empty() {
        "0"
    } else {
        int_trimmed
    };
    let frac_clean = frac_part.map(|f| f.trim_end_matches('0'));
    let body = match frac_clean {
        Some(f) if !f.is_empty() => format!("{int_clean}.{f}"),
        _ => int_clean.to_owned(),
    };
    if negative && body != "0" {
        format!("-{body}")
    } else {
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_verified_integers_and_decimals_in_de_and_en() {
        let source = r#"["name","total","rate"]
["Alpha",1234.5,0.25]
["Beta",17,12.0]"#;
        let de_report =
            "Alpha erreicht 1.234,50 bei einer Rate von 0,25. Beta hat 17 Einträge und 12%.";
        assert!(
            check_numbers(de_report, &[source], Language::De)
                .unverified
                .is_empty()
        );

        let en_report = "Alpha reached 1,234.50 with rate 0.25, while Beta had 17 and 12.";
        assert!(
            check_numbers(en_report, &[source], Language::En)
                .unverified
                .is_empty()
        );
    }

    #[test]
    fn reports_unverified_and_invented_totals_deduplicated() {
        let source = "error, 17x, line 4: timeout\nwarning, 3x, line 9: retry\n";
        let report =
            "Es gab insgesamt 20 Probleme (17 Fehler, 3 Warnungen), davon 42 kritisch und 20 neu.";
        let check = check_numbers(report, &[source], Language::De);
        assert_eq!(check.unverified, vec!["20", "42"]);
        assert_eq!(
            check.warning().as_deref(),
            Some("report mentions numbers not found in the input data: 20, 42")
        );
    }

    #[test]
    fn ignores_leading_list_markers_but_checks_inline_numbers() {
        let source = "error, 17x, line 4: connection refused\n";
        let report = "1. Fehler in Zeile 4 trat 17-mal auf.\n2) Keine weiteren Fehler.\n- 3. Ende.";
        assert!(
            check_numbers(report, &[source], Language::De)
                .unverified
                .is_empty()
        );

        let with_decimal_start = "1.5 Fehler traten auf.";
        assert_eq!(
            check_numbers(with_decimal_start, &[source], Language::En).unverified,
            vec!["1.5"]
        );
    }

    #[test]
    fn preserves_ips_versions_and_negative_signs() {
        let source = "error, 5x, line 1: host 127.0.0.1 returned -12.50";
        let ok = "Host 127.0.0.1 meldete 5-mal den Wert -12,5 in Zeile 1.";
        assert!(
            check_numbers(ok, &[source], Language::De)
                .unverified
                .is_empty()
        );

        let wrong_sign = "Host 127.0.0.1 meldete den Wert 12,5.";
        assert_eq!(
            check_numbers(wrong_sign, &[source], Language::De).unverified,
            vec!["12,5"]
        );
    }

    #[test]
    fn json_array_commas_do_not_merge_adjacent_numbers() {
        let source = "[100,200]";
        assert!(
            check_numbers("Values are 100 and 200.", &[source], Language::En)
                .unverified
                .is_empty()
        );
        assert_eq!(
            check_numbers("Total is 100200.", &[source], Language::En).unverified,
            vec!["100200"]
        );
    }

    #[test]
    fn handles_empty_inputs_and_hex_literals() {
        assert!(check_numbers("", &[""], Language::En).unverified.is_empty());
        let source = "error, 2x, line 1: code 0x1a failed";
        assert!(
            check_numbers(
                "Code 0x1a failed 2 times on line 1.",
                &[source],
                Language::En
            )
            .unverified
            .is_empty()
        );
    }
}
