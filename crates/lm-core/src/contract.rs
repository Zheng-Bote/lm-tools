//! Einheitlicher JSON-Contract aller Werkzeuge (siehe ADR 0002).
//!
//! Jeder Aufruf mit `--json` schreibt genau einen [`Envelope`] auf stdout, auch
//! im Fehlerfall. Alle Felder sind immer vorhanden; nicht Zutreffendes ist `null`.
//! Das Schema steht in `docs/contract/envelope.v1.schema.json`.

use crate::language::Language;
use serde::Serialize;
use serde_json::Value;

/// Steigt nur bei inkompatiblen Änderungen.
pub const CONTRACT: &str = "lm-tools/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Error,
}

/// Maschinenlesbare Fehlerursache, stabil innerhalb einer Contract-Version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Falsche Parameter.
    Usage,
    /// Eingabe fehlt, ist leer oder nicht lesbar.
    Input,
    /// Kein passendes Modell oder es lässt sich nicht laden.
    Model,
    /// Fehler bei der Texterzeugung.
    Generation,
    /// Ein Programm wie `git` oder `gh` oder ein Dienst im Netz ist gescheitert.
    External,
    /// Alles Übrige.
    Internal,
}

impl ErrorCode {
    #[must_use]
    pub fn exit_code(self) -> u8 {
        match self {
            Self::Usage => 2,
            Self::Input => 3,
            Self::Model => 4,
            Self::Generation => 5,
            Self::External => 6,
            Self::Internal => 1,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorInfo {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Meta {
    /// Name der verwendeten Modelldatei.
    pub model: Option<String>,
    /// Sprache der Eingabe.
    pub language: Option<Language>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Envelope {
    pub contract: &'static str,
    pub tool: &'static str,
    pub tool_version: &'static str,
    /// Unterbefehl; `null`, wenn schon die Parameter ungültig waren.
    pub command: Option<&'static str>,
    pub status: Status,
    /// Ergebnis des Befehls; `null` bei Fehlern.
    pub data: Option<Value>,
    pub error: Option<ErrorInfo>,
    pub warnings: Vec<String>,
    pub meta: Meta,
}

/// Kennung des aufrufenden Werkzeugs.
#[derive(Debug, Clone, Copy)]
pub struct Tool {
    pub name: &'static str,
    pub version: &'static str,
}

impl Envelope {
    #[must_use]
    pub fn ok(
        tool: Tool,
        command: &'static str,
        data: Value,
        warnings: Vec<String>,
        meta: Meta,
    ) -> Self {
        Self {
            contract: CONTRACT,
            tool: tool.name,
            tool_version: tool.version,
            command: Some(command),
            status: Status::Ok,
            data: Some(data),
            error: None,
            warnings,
            meta,
        }
    }

    #[must_use]
    pub fn error(
        tool: Tool,
        command: Option<&'static str>,
        error: ErrorInfo,
        warnings: Vec<String>,
        meta: Meta,
    ) -> Self {
        Self {
            contract: CONTRACT,
            tool: tool.name,
            tool_version: tool.version,
            command,
            status: Status::Error,
            data: None,
            error: Some(error),
            warnings,
            meta,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const TOOL: Tool = Tool {
        name: "lm-test",
        version: "1.2.3",
    };

    #[test]
    fn success_has_all_fields() {
        let meta = Meta {
            model: Some("m.gguf".to_owned()),
            language: Some(Language::De),
            duration_ms: 7,
        };
        let envelope = Envelope::ok(TOOL, "tag", json!({"tags": ["a"]}), vec![], meta);
        assert_eq!(
            serde_json::to_value(envelope).unwrap(),
            json!({
                "contract": "lm-tools/v1", "tool": "lm-test", "tool_version": "1.2.3",
                "command": "tag", "status": "ok", "data": {"tags": ["a"]}, "error": null,
                "warnings": [], "meta": {"model": "m.gguf", "language": "de", "duration_ms": 7}
            })
        );
    }

    #[test]
    fn error_has_the_same_fields() {
        let info = ErrorInfo {
            code: ErrorCode::Usage,
            message: "falsch".to_owned(),
        };
        let envelope = Envelope::error(TOOL, None, info, vec![], Meta::default());
        assert_eq!(
            serde_json::to_value(envelope).unwrap(),
            json!({
                "contract": "lm-tools/v1", "tool": "lm-test", "tool_version": "1.2.3",
                "command": null, "status": "error", "data": null,
                "error": {"code": "usage", "message": "falsch"},
                "warnings": [], "meta": {"model": null, "language": null, "duration_ms": 0}
            })
        );
    }
}
