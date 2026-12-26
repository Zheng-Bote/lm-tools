//! Die Routing-Matrix: welche Art von Aufgabe an wen geht.

use lm_core::tasks::classify::Category;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const DEFAULT: &str = include_str!("routes.toml");

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub name: String,
    pub description: String,
    pub agent: String,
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
        assert!(parse(DEFAULT).unwrap().len() >= 2);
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
}
