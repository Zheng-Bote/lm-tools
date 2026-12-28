//! Die Routing-Matrix: welche Art von Aufgabe an wen geht.

use lm_core::tasks::classify::Category;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const DEFAULT: &str = include_str!("routes.toml");
const MAX_PATTERNS_PER_ROUTE: usize = 64;
const MAX_PATTERN_CHARS: usize = 256;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub name: String,
    pub description: String,
    pub agent: String,
    /// Optionale Regex-Muster für den deterministischen Fast-Path ohne Modell.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patterns: Vec<String>,
    #[serde(skip)]
    compiled: Vec<Regex>,
}

/// Eindeutiger Fast-Path-Treffer einer Regel.
#[derive(Debug)]
pub struct FastPathMatch<'a> {
    pub route: &'a Route,
    pub pattern: &'a str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    route: Vec<Route>,
}

pub fn parse(text: &str) -> Result<Vec<Route>, String> {
    let mut routes = toml::from_str::<File>(text)
        .map_err(|e| e.to_string())?
        .route;
    for route in &mut routes {
        for field in [&mut route.name, &mut route.description, &mut route.agent] {
            *field = field.trim().to_owned();
            if field.is_empty() {
                return Err("name, description, and agent must not be empty".to_owned());
            }
        }
        if route.patterns.len() > MAX_PATTERNS_PER_ROUTE {
            return Err(format!(
                "route {:?} has more than {MAX_PATTERNS_PER_ROUTE} patterns",
                route.name
            ));
        }
        route.compiled = Vec::with_capacity(route.patterns.len());
        for pattern in &route.patterns {
            if pattern.is_empty() {
                return Err(format!("route {:?} contains an empty pattern", route.name));
            }
            if pattern.chars().count() > MAX_PATTERN_CHARS {
                return Err(format!(
                    "route {:?} contains a pattern longer than {MAX_PATTERN_CHARS} characters",
                    route.name
                ));
            }
            let compiled = Regex::new(pattern).map_err(|e| {
                format!("route {:?} has invalid regex {pattern:?}: {e}", route.name)
            })?;
            route.compiled.push(compiled);
        }
    }
    if routes.len() < 2 {
        return Err("at least two [[route]] entries are required".to_owned());
    }
    let mut names = HashSet::new();
    if let Some(double) = routes.iter().find(|route| !names.insert(&route.name)) {
        return Err(format!("the name {:?} is duplicated", double.name));
    }
    Ok(routes)
}

/// Prüft die optionalen `patterns`. Nur wenn genau eine Route trifft, greift der Fast-Path;
/// bei null oder mehreren Treffern entscheidet weiterhin das Modell.
pub fn match_fast_path<'a>(routes: &'a [Route], prompt: &str) -> Option<FastPathMatch<'a>> {
    let mut matched: Option<FastPathMatch<'a>> = None;
    for route in routes {
        if let Some((index, _)) = route
            .compiled
            .iter()
            .enumerate()
            .find(|(_, regex)| regex.is_match(prompt))
        {
            if matched.is_some() {
                // Konflikt zwischen zwei Routen: lieber das Modell entscheiden lassen.
                return None;
            }
            matched = Some(FastPathMatch {
                route,
                pattern: &route.patterns[index],
            });
        }
    }
    matched
}

pub fn categories(routes: &[Route]) -> Vec<Category> {
    routes
        .iter()
        .map(|route| Category {
            name: route.name.clone(),
            description: Some(route.description.clone()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matrix_is_valid() {
        let routes = parse(DEFAULT).unwrap();
        assert!(routes.len() >= 2);
        assert!(routes.iter().all(|r| r.patterns.is_empty()));
    }

    #[test]
    fn rejects_broken_matrices() {
        let route = "[[route]]\nname = \"a\"\ndescription = \"x\"\nagent = \"y\"\n";
        assert!(parse(route).unwrap_err().contains("at least two"));
        assert!(parse(&route.repeat(2)).unwrap_err().contains("duplicated"));
        assert!(parse("[[route]]\nname = \"a\"").is_err());
        let empty = route.replace("\"y\"", "\" \"");
        assert!(parse(&empty).unwrap_err().contains("empty"));
    }

    #[test]
    fn validates_and_matches_fast_path_patterns() {
        let toml = r#"
[[route]]
name = "shell"
description = "run commands"
agent = "opencode"
patterns = ["(?i)^git\\s+status\\b", "(?i)\\bcargo\\s+test\\b"]

[[route]]
name = "review"
description = "review diffs"
agent = "agy"
patterns = ["(?i)\\breview\\b"]
"#;
        let routes = parse(toml).unwrap();

        let hit = match_fast_path(&routes, "git status").unwrap();
        assert_eq!(hit.route.name, "shell");
        assert_eq!(hit.route.agent, "opencode");

        assert!(match_fast_path(&routes, "explain Rust lifetimes").is_none());
        // Konflikt beider Routen fällt auf das Modell zurück.
        assert!(match_fast_path(&routes, "review cargo test output").is_none());
    }

    #[test]
    fn rejects_invalid_empty_or_oversized_patterns() {
        let bad_regex = r#"
[[route]]
name = "a"
description = "x"
agent = "y"
patterns = ["[unclosed"]
[[route]]
name = "b"
description = "x"
agent = "y"
"#;
        assert!(parse(bad_regex).unwrap_err().contains("invalid regex"));

        let empty_pat = bad_regex.replace("[unclosed", "");
        assert!(parse(&empty_pat).unwrap_err().contains("empty pattern"));

        let long_pat = bad_regex.replace("[unclosed", &"a".repeat(MAX_PATTERN_CHARS + 1));
        assert!(parse(&long_pat).unwrap_err().contains("longer than"));

        let too_many = format!(
            "[[route]]\nname=\"a\"\ndescription=\"x\"\nagent=\"y\"\npatterns=[{}]\n\
             [[route]]\nname=\"b\"\ndescription=\"x\"\nagent=\"y\"\n",
            vec!["\"x\""; MAX_PATTERNS_PER_ROUTE + 1].join(",")
        );
        assert!(parse(&too_many).unwrap_err().contains("more than"));
    }
}
