//! Suche im Vault und Laden der Kapitel zu den Treffern.

use crate::chapter;
use crate::mcp::Client;
use lm_cli::{ErrorCode, Failure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;

/// Größte Seite, die `vault_document` liefert.
const PAGE: usize = 200_000;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Hit {
    pub path: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub snippet: String,
}

impl Hit {
    /// Titel des Dokuments, sonst sein Dateiname.
    pub fn name(&self) -> &str {
        let file = self.path.rsplit(['/', '\\']).next().unwrap_or(&self.path);
        self.title
            .as_deref()
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| file.strip_suffix(".md").unwrap_or(file))
    }
}

/// Ein geladenes Kapitel; `result` zählt die Treffer ab 1.
#[derive(Debug, Serialize)]
pub struct Loaded {
    pub result: usize,
    pub path: String,
    pub heading: Option<String>,
    pub content: String,
}

#[derive(Deserialize)]
struct SearchResponse {
    results: Vec<Hit>,
}

#[derive(Deserialize)]
struct RetrieveResponse {
    sources: Vec<Hit>,
}

#[derive(Deserialize)]
struct Page {
    content: String,
    truncated: bool,
    #[serde(default)]
    next_offset: usize,
}

/// Volltextsuche; nennt nur Dokumente, keine Kapitel.
pub fn search(client: &mut Client, query: &str, limit: usize) -> Result<Vec<Hit>, Failure> {
    let arguments = json!({ "query": query, "limit": limit });
    let response: SearchResponse = client.call("vault_search", &arguments)?;
    Ok(response.results)
}

/// Hybride Suche mit Vektoren und Wissensgraph; nennt Kapitel.
pub fn retrieve(
    client: &mut Client,
    question: &str,
    scope_paths: &[String],
    scope_tags: &[String],
    mode: Option<&str>,
) -> Result<Vec<Hit>, Failure> {
    let mut arguments = json!({ "question": question });
    if !scope_paths.is_empty() {
        arguments["scope_paths"] = json!(scope_paths);
    }
    if !scope_tags.is_empty() {
        arguments["scope_tags"] = json!(scope_tags);
    }
    if let Some(mode) = mode {
        arguments["mode"] = Value::from(mode);
    }
    let response: RetrieveResponse = client.call("vault_retrieve", &arguments)?;
    Ok(response.sources)
}

/// Lädt die Kapitel in der Reihenfolge der Treffer. Was schon in einem früheren
/// Kapitel steht, kommt nicht noch einmal; jede Auslassung ergibt einen Hinweis.
pub fn load(
    client: &mut Client,
    hits: &[Hit],
    max_chars: usize,
    warnings: &mut Vec<String>,
) -> Result<Vec<Loaded>, Failure> {
    let mut documents: HashMap<&str, String> = HashMap::new();
    let mut loaded: Vec<Loaded> = Vec::new();
    for (index, hit) in hits.iter().enumerate() {
        let result = index + 1;
        if !documents.contains_key(hit.path.as_str()) {
            documents.insert(&hit.path, document(client, &hit.path)?);
        }
        let markdown = &documents[hit.path.as_str()];
        let chapters = chapter::chapters(markdown);
        let Some(chapter) =
            chapter::find(&chapters, markdown, hit.section.as_deref(), &hit.snippet)
        else {
            warnings.push(format!(
                "Treffer {result} ({}): kein Kapitel zugeordnet, ausgelassen",
                hit.name()
            ));
            continue;
        };
        let mut content = markdown[chapter.full.clone()].trim();
        let mut length = content.chars().count();
        let mut notes = Vec::new();
        if length > max_chars && chapter.own != chapter.full {
            content = markdown[chapter.own.clone()].trim();
            length = content.chars().count();
            notes.push(format!(
                "Treffer {result} ({}): Kapitel länger als {max_chars} Zeichen, ohne Unterkapitel geladen",
                hit.name()
            ));
        }
        if length > max_chars {
            notes.push(format!(
                "Treffer {result} ({}): {length} Zeichen ohne weitere Überschrift, vollständig geladen",
                hit.name()
            ));
        }
        if let Some(earlier) = loaded
            .iter()
            .find(|earlier| earlier.content.contains(content))
        {
            warnings.push(format!(
                "Treffer {result} ({}): schon in Treffer {} enthalten",
                hit.name(),
                earlier.result
            ));
            continue;
        }
        warnings.append(&mut notes);
        loaded.push(Loaded {
            result,
            path: hit.path.clone(),
            heading: chapter.heading.clone(),
            content: content.to_owned(),
        });
    }
    Ok(loaded)
}

/// Liest ein Dokument vollständig, Seite für Seite.
fn document(client: &mut Client, path: &str) -> Result<String, Failure> {
    let mut text = String::new();
    let mut offset = 0;
    loop {
        let arguments = json!({ "path": path, "offset": offset, "max_chars": PAGE });
        let page: Page = client.call("vault_document", &arguments)?;
        text.push_str(&page.content);
        if !page.truncated {
            return Ok(text);
        }
        if page.next_offset <= offset {
            return Err(Failure::new(
                ErrorCode::External,
                format!("{path}: der Server liefert keine weitere Seite"),
            ));
        }
        offset = page.next_offset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_falls_back_to_the_file() {
        let mut hit = Hit {
            path: "/vault/a/Buch.md".to_owned(),
            title: None,
            section: None,
            snippet: String::new(),
        };
        assert_eq!(hit.name(), "Buch");
        hit.title = Some("Titel".to_owned());
        assert_eq!(hit.name(), "Titel");
    }
}
