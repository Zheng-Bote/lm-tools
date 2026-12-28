//! Zerlegt Logs in Einträge und fasst gleichartige Meldungen zusammen.

use crate::anomaly::{Anomaly, Collector};
use regex::{Captures, Regex};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// Schweregrad, der schwerste zuerst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Fatal,
    Error,
    Warning,
    Info,
    Debug,
    Trace,
    /// Kein Schweregrad erkennbar.
    Other,
}

impl Level {
    pub const ALL: [Self; 7] = [
        Self::Fatal,
        Self::Error,
        Self::Warning,
        Self::Info,
        Self::Debug,
        Self::Trace,
        Self::Other,
    ];

    fn parse(word: &str) -> Self {
        match word.to_lowercase().as_str() {
            "fatal" | "critical" | "crit" | "emerg" | "alert" | "panic" => Self::Fatal,
            "error" | "err" => Self::Error,
            "warning" | "warn" => Self::Warning,
            "info" | "notice" => Self::Info,
            "debug" => Self::Debug,
            "trace" => Self::Trace,
            _ => Self::Other,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fatal => "fatal",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
            Self::Other => "other",
        }
    }
}

/// Meldungen, die sich nur in Zahlen, Kennungen und Zeiten unterscheiden.
#[derive(Debug, Clone, Serialize)]
pub struct Group {
    pub level: Level,
    pub count: usize,
    /// Zeilennummer des ersten Vorkommens, ab 1.
    pub first_line: usize,
    pub template: String,
    /// Der erste Eintrag im Wortlaut, ohne Folgezeilen.
    pub example: String,
}

#[derive(Debug, Serialize)]
pub struct Stats {
    pub lines: usize,
    /// Einträge ohne ihre Folgezeilen, etwa Stacktraces.
    pub entries: usize,
    pub first_timestamp: Option<String>,
    pub last_timestamp: Option<String>,
    pub levels: BTreeMap<&'static str, usize>,
    /// Nach Schweregrad, dann nach Häufigkeit.
    pub groups: Vec<Group>,
    /// Erkannte Fehler-Spikes in Zeitfenstern, nach Score absteigend.
    pub anomalies: Vec<Anomaly>,
}

struct Patterns {
    upper: Regex,
    field: Regex,
    marked: Regex,
    timestamp: Regex,
    variable: Regex,
}

impl Patterns {
    fn new() -> Self {
        const WORDS: &str =
            "FATAL|CRITICAL|CRIT|EMERG|ALERT|PANIC|ERROR|ERR|WARNING|WARN|NOTICE|INFO|DEBUG|TRACE";
        let regex = |pattern: &str| Regex::new(pattern).expect("the expression is valid");
        Self {
            upper: regex(&format!(r"\b({WORDS})\b")),
            field: regex(&format!(
                r#"(?i)\b(?:level|severity)"?\s*[=:]\s*"?({WORDS})\b"#
            )),
            // Kleingeschrieben zählt das Wort nur in Klammern oder am Anfang der Meldung,
            // sonst wäre „no error: 0“ ein Fehler.
            marked: regex(&format!(
                r"(?i)[\[<]({WORDS})[\]>]|(?:^|[:\]\dZ]\s+)({WORDS}):"
            )),
            timestamp: regex(
                r"\d{4}[-/]\d{2}[-/]\d{2}[T ]\d{2}:\d{2}:\d{2}(?:[.,]\d+)?(?:Z|[+-]\d{2}:?\d{2})?|\b(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+\d{1,2} \d{2}:\d{2}:\d{2}\b",
            ),
            variable: regex(
                r"(?P<id>\b[0-9a-fA-F]{8}-(?:[0-9a-fA-F]{4}-){3}[0-9a-fA-F]{12}\b)|(?P<ip>\b\d{1,3}(?:\.\d{1,3}){3}\b)|(?P<hex>\b0x[0-9a-fA-F]+\b)|(?P<word>\b[0-9a-fA-F]{8,}\b)|(?P<n>\d+)",
            ),
        }
    }

    fn level(&self, line: &str) -> Level {
        let head: String = line.chars().take(200).collect();
        // Ein ausdrückliches Feld gilt mehr als ein Wort im Text der Meldung.
        if let Some(word) = self.field.captures(&head).and_then(|c| c.get(1)) {
            return Level::parse(word.as_str());
        }
        let upper = self.upper.captures(&head).and_then(|c| c.get(1));
        let marked = self
            .marked
            .captures(&head)
            .and_then(|c| c.get(1).or_else(|| c.get(2)));
        [upper, marked]
            .into_iter()
            .flatten()
            .min_by_key(regex::Match::start)
            .map_or(Level::Other, |word| Level::parse(word.as_str()))
    }

    /// Folgezeilen sind eingerückt oder gehören erkennbar zu einem Stacktrace.
    fn is_continuation(&self, line: &str) -> bool {
        let trimmed = line.trim_start();
        // Manche Logs rücken jede Zeile ein; ein Zeitstempel beginnt immer einen Eintrag.
        let dated = self.timestamp.find(trimmed).is_some_and(|m| m.start() <= 1);
        !dated
            && (trimmed.len() < line.len()
                || line.starts_with("Caused by")
                || line.starts_with("Traceback"))
    }

    fn template(&self, line: &str) -> String {
        let line = self.timestamp.replace_all(line, "<time>");
        self.variable
            .replace_all(&line, |c: &Captures<'_>| {
                if let Some(word) = c.name("word") {
                    let word = word.as_str();
                    let digits = word.chars().filter(char::is_ascii_digit).count();
                    return match digits {
                        // Ein gewöhnliches Wort wie „deadbeef“ bleibt stehen.
                        0 => word.to_owned(),
                        n if n == word.len() => "<n>".to_owned(),
                        _ => "<hex>".to_owned(),
                    };
                }
                let kind = ["id", "ip", "hex"].iter().find(|k| c.name(k).is_some());
                format!("<{}>", kind.unwrap_or(&"n"))
            })
            .trim()
            .to_owned()
    }
}

#[cfg(test)]
pub fn analyze(text: &str) -> Stats {
    analyze_with_bucket(text, crate::anomaly::DEFAULT_BUCKET_SECS)
}

pub fn analyze_with_bucket(text: &str, bucket_secs: u64) -> Stats {
    let patterns = Patterns::new();
    let mut groups: HashMap<(Level, String), Group> = HashMap::new();
    let mut levels: BTreeMap<&'static str, usize> =
        Level::ALL.iter().map(|level| (level.name(), 0)).collect();
    let mut collector = Collector::new(bucket_secs);
    let (mut lines, mut entries) = (0, 0);
    let (mut first, mut last) = (None, None);

    for (index, line) in text.lines().enumerate() {
        lines += 1;
        if line.trim().is_empty() || (entries > 0 && patterns.is_continuation(line)) {
            continue;
        }
        entries += 1;
        let level = patterns.level(line);
        if let Some(found) = patterns.timestamp.find(line) {
            let found = found.as_str().to_owned();
            collector.record(&found, level <= Level::Warning);
            first.get_or_insert_with(|| found.clone());
            last = Some(found);
        }
        *levels.entry(level.name()).or_default() += 1;
        let template = patterns.template(line);
        groups
            .entry((level, template))
            .and_modify(|group| group.count += 1)
            .or_insert_with_key(|(level, template)| Group {
                level: *level,
                count: 1,
                first_line: index + 1,
                template: template.clone(),
                example: line.trim().to_owned(),
            });
    }

    let mut groups: Vec<Group> = groups.into_values().collect();
    groups.sort_by_key(|g| (g.level, std::cmp::Reverse(g.count), g.first_line));
    Stats {
        lines,
        entries,
        first_timestamp: first,
        last_timestamp: last,
        levels,
        groups,
        anomalies: collector.detect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_similar_messages() {
        let stats = analyze(
            "2026-12-25T10:00:00Z INFO start\n\
             2026-12-25T10:00:01Z ERROR timeout after 30 ms from 10.0.0.1\n\
             \tat foo.rs:12\n\
             Caused by: io\n\
             \n\
             2026-12-25T10:00:09Z ERROR timeout after 45 ms from 10.0.0.2\n",
        );
        assert_eq!((stats.lines, stats.entries), (6, 3));
        assert_eq!(stats.levels["error"], 2);
        assert_eq!(stats.levels["info"], 1);
        let top = &stats.groups[0];
        assert_eq!((top.level, top.count, top.first_line), (Level::Error, 2, 2));
        assert_eq!(top.template, "<time> ERROR timeout after <n> ms from <ip>");
        assert_eq!(
            stats.first_timestamp.as_deref(),
            Some("2026-12-25T10:00:00Z")
        );
        assert_eq!(
            stats.last_timestamp.as_deref(),
            Some("2026-12-25T10:00:09Z")
        );
    }

    #[test]
    fn detects_levels_in_common_formats() {
        let patterns = Patterns::new();
        for (line, level) in [
            (r#"{"level":"warn","msg":"disk"}"#, Level::Warning),
            ("time=1 level=error msg=x", Level::Error),
            ("[debug] cache", Level::Debug),
            ("error: linker failed", Level::Error),
            ("Dec 25 10:00:00 host app[1]: CRITICAL down", Level::Fatal),
            ("INFO: no error: found", Level::Info),
            ("check finished, no error found", Level::Other),
            ("finished with no error", Level::Other),
            ("2026-12-25T10:00:00Z check ok, no error: 0", Level::Other),
            ("2026-12-25T10:00:00Z error: disk full", Level::Error),
            (r#"{"msg":"upstream ERROR","level":"info"}"#, Level::Info),
        ] {
            assert_eq!(patterns.level(line), level, "{line}");
        }
    }

    #[test]
    fn indented_log_keeps_its_entries() {
        let stats =
            analyze("  2026-12-25 10:00:00 ERROR a\n    at x\n  2026-12-25 10:00:01 INFO b\n");
        assert_eq!(stats.entries, 2);
    }

    #[test]
    fn words_are_not_mistaken_for_hex() {
        let patterns = Patterns::new();
        assert_eq!(patterns.template("facade deadbeef"), "facade deadbeef");
        assert_eq!(patterns.template("commit 3b42ccb23d6b"), "commit <hex>");
        assert_eq!(patterns.template("id DEADBEEF1234"), "id <hex>");
        assert_eq!(patterns.template("id abcdef12"), "id <hex>");
        assert_eq!(patterns.template("job 123456789"), "job <n>");
    }
}
