//! Deklarative TOML-Policies und Validierung der Regex-Regeln.

use clap::ValueEnum;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const DEFAULT: &str = include_str!("policies.toml");
const MAX_RULES: usize = 256;
const MAX_PATTERNS_PER_RULE: usize = 32;
const MAX_PATTERN_CHARS: usize = 256;

/// Schweregrad, geordnet vom kritischsten zum niedrigsten.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

impl Severity {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }

    /// Prüft, ob dieser Schweregrad mindestens so schwer wie `min` ist.
    #[must_use]
    pub fn meets(self, min: Self) -> bool {
        self <= min
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub severity: Severity,
    pub description: String,
    pub patterns: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mitigations: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip)]
    compiled_patterns: Vec<Regex>,
    #[serde(skip)]
    compiled_mitigations: Vec<Regex>,
}

impl Rule {
    /// Gibt `true` zurück, wenn die Zeile ein Muster trifft und keine Entschärfung greift.
    #[must_use]
    pub fn matches_line(&self, line: &str) -> bool {
        if !self.compiled_patterns.iter().any(|re| re.is_match(line)) {
            return false;
        }
        !self.compiled_mitigations.iter().any(|re| re.is_match(line))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PolicyFile {
    rule: Vec<Rule>,
}

pub fn parse(text: &str) -> Result<Vec<Rule>, String> {
    let mut rules = toml::from_str::<PolicyFile>(text)
        .map_err(|e| e.to_string())?
        .rule;
    if rules.is_empty() {
        return Err("at least one [[rule]] entry is required".to_owned());
    }
    if rules.len() > MAX_RULES {
        return Err(format!("at most {MAX_RULES} rules are allowed"));
    }
    let mut ids = HashSet::new();
    for rule in &mut rules {
        rule.id = rule.id.trim().to_owned();
        rule.description = rule.description.trim().to_owned();
        if rule.id.is_empty() || rule.description.is_empty() {
            return Err("rule id and description must not be empty".to_owned());
        }
        if !ids.insert(rule.id.clone()) {
            return Err(format!("rule id {:?} is duplicated", rule.id));
        }
        if rule.patterns.is_empty() {
            return Err(format!(
                "rule {:?} must define at least one pattern",
                rule.id
            ));
        }
        rule.compiled_patterns = compile_list(&rule.id, "patterns", &rule.patterns)?;
        rule.compiled_mitigations = compile_list(&rule.id, "mitigations", &rule.mitigations)?;
        rule.reference = rule
            .reference
            .take()
            .map(|r| r.trim().to_owned())
            .filter(|r| !r.is_empty());
        rule.hint = rule
            .hint
            .take()
            .map(|h| h.trim().to_owned())
            .filter(|h| !h.is_empty());
    }
    Ok(rules)
}

fn compile_list(rule_id: &str, field: &str, raw: &[String]) -> Result<Vec<Regex>, String> {
    if raw.len() > MAX_PATTERNS_PER_RULE {
        return Err(format!(
            "rule {rule_id:?} has more than {MAX_PATTERNS_PER_RULE} entries in {field}"
        ));
    }
    let mut out = Vec::with_capacity(raw.len());
    for pattern in raw {
        if pattern.is_empty() {
            return Err(format!(
                "rule {rule_id:?} contains an empty regex in {field}"
            ));
        }
        if pattern.chars().count() > MAX_PATTERN_CHARS {
            return Err(format!(
                "rule {rule_id:?} contains a regex longer than {MAX_PATTERN_CHARS} characters in {field}"
            ));
        }
        let compiled = Regex::new(pattern).map_err(|e| {
            format!("rule {rule_id:?} has invalid regex {pattern:?} in {field}: {e}")
        })?;
        out.push(compiled);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policies_are_valid() {
        let rules = parse(DEFAULT).unwrap();
        assert!(rules.len() >= 4);
    }

    #[test]
    fn rejects_invalid_duplicate_or_empty_policies() {
        let one = "[[rule]]\nid = \"R1\"\nseverity = \"high\"\ndescription = \"d\"\npatterns = [\"foo\"]\n";
        assert!(parse(&one.repeat(2)).unwrap_err().contains("duplicated"));
        assert!(
            parse(&one.replace("foo", "[broken"))
                .unwrap_err()
                .contains("invalid regex")
        );
        assert!(
            parse(&one.replace("[\"foo\"]", "[]"))
                .unwrap_err()
                .contains("at least one")
        );
        assert!(parse("rule = []\n").unwrap_err().contains("at least one"));
    }

    #[test]
    fn mitigation_suppresses_matching_line() {
        let rules = parse(DEFAULT).unwrap();
        let weak_hash = rules.iter().find(|r| r.id == "SEC-WEAK-HASH").unwrap();
        assert!(weak_hash.matches_line("let h = hashlib.md5(data)"));
        assert!(!weak_hash.matches_line("let h = hashlib.sha256(data) // replaces md5"));
    }
}
