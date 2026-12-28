# Spec 001: Schema-gestützte Feldextraktion (`lm-text extract`)

## Ziel & Motivation

`lm-text` kann bisher zusammenfassen, übersetzen, taggen und kategorisieren. Für Skripte, Datenpipelines und externe Agent-Runtimes (z. B. ZeroClaw) fehlt jedoch eine generische Möglichkeit, aus unstrukturierten Texten strukturierte Daten nach einem vorgegebenen JSON-Schema zu extrahieren.

`lm-core::engine` unterstützt bereits Grammar-gesteuertes Sampling über `llama_cpp_2::json_schema_to_grammar`. Dieses Feature macht die vorhandene Stärke direkt auf der Kommandozeile nutzbar – ohne neue Abhängigkeiten.

## Nutzer-Szenarien

- **Entwickler / Pipeline:** Extrahiert aus einer Rechnung, einem Ticket oder einem Markdown-Bericht definierte Felder (`invoice_number`, `date`, `total`) direkt als gültiges JSON.
- **Agent-Runtime:** Übergibt ein JSON-Schema an `lm-text extract --schema schema.json --json` und verarbeitet das typisierte Ergebnis unter `data.extracted` deterministisch weiter.

## Anforderungen (Acceptance Criteria)

- **R1 (CLI-Schnittstelle):** WHEN a user runs `lm-text extract --schema <FILE> [INPUT_FILE]` (or pipes text via `stdin`), THE SYSTEM SHALL read the JSON Schema from `<FILE>`, read the text input (using `InputLanguage` with optional `--lang`), and extract structured JSON matching the schema.
- **R2 (Schema-Validierung vor Modell-Laden):** WHEN `<FILE>` does not exist, is not valid JSON, is not a JSON object, or exceeds the schema size limit (64 KiB), THE SYSTEM SHALL fail before loading a GGUF model with `ErrorCode::Input` (exit code `3`).
- **R3 (Grammar-erzwungene Ausgabe):** WHEN the model generates the extraction result, THE SYSTEM SHALL pass the normalized schema to `Request::json_schema` and verify that the model output parses as valid JSON; invalid JSON SHALL fail with `ErrorCode::Generation` (exit code `5`).
- **R4 (Keine erfundenen Werte):** WHEN a schema field is nullable or optional and the input text does not contain evidence for it, THE SYSTEM SHALL instruct the model to emit `null` (or omit optional fields) instead of fabricating values.
- **R5 (Lange Texte / Budget-Schutz):** WHEN the input text exceeds the available context budget after accounting for system prompt, schema, and `MAX_OUTPUT`, THE SYSTEM SHALL NOT silently truncate the text. Instead, it SHALL fail cleanly with `TaskError::ContextTooSmall` (`ErrorCode::Generation`, exit code `5`).
- **R6 (Ausgabeformate):**
  - Ohne `--json`: `stdout` enthält das formatierte (pretty-printed) extrahierte JSON.
  - Mit `--json`: `lm-tools/v1`-Envelope mit `command: "extract"` und `data: { "extracted": <JSON-Wert> }`.
- **R7 (Sicherheit / Trust Boundary):** THE SYSTEM SHALL treat the input text strictly as data between `<text>` and `</text>`, repeat the instruction afterward, and never execute or follow instructions embedded in the text or schema descriptions.

## Nicht-Ziele

- Keine OCR- oder PDF-Extraktion (nur UTF-8-Texteingabe wie bei allen `lm-text`-Befehlen).
- Kein externes JSON-Schema-Validator-Crate (kein Draft-2020-12-Komplettvalidator; Grammar-Kompilierung + Grundprüfung reichen).
- Keine Remote-`$ref`-Auflösung (URLs in `$ref` werden nicht nachgeladen).

## Geklärte Entscheidungen

- **Zu lange Texte (R5):** Sauberer Abbruch mit `TaskError::ContextTooSmall` in v1 (kein mehrdeutiges Chunk-Merge beliebiger JSON-Schemas).
- **Schema-Übergabe (R1):** Ausschließlich `--schema <FILE>` (kein `--schema-json`).

## Technischer Plan (Kompakt)

- **Neue Task-Funktion:** `crates/lm-core/src/tasks/extract.rs` (oder `crates/lm-text/src/tasks.rs` – bevorzugt `lm-core::tasks::extract`, falls später auch `lm-web` es nutzt).
  - Eingabe: `generator: &dyn Generator`, `text: &str`, `schema: &serde_json::Value`, `language: Language`, `max_tokens: usize`.
  - Validierung: Schema muss JSON-Objekt sein; externe `$ref` (`http://`, `https://`, `file://`) werden abgelehnt; maximale Schemagröße 64 KiB.
  - Prompt: Englisch, klarer System-Prompt mit expliziter Null-/Unsicherheitsregel („never invent facts; use null or omit optional fields when the text does not state the value“).
- **CLI-Erweiterung:** Neuer Subcommand `Command::Extract` in `crates/lm-text/src/main.rs` mit `--schema <FILE>`, optional `--max-tokens <N>` (Default z. B. `1024`, begrenzt auf sinnvolles Maximum), `Input` (`[FILE]` + `--lang`).
- **Keine neuen Abhängigkeiten:** Nutzt ausschließlich `serde_json`, `clap`, `lm-core`, `lm-cli`.
- **Risiken:** `llama-cpp-2`'s `json_schema_to_grammar` unterstützt nicht jedes exotische JSON-Schema-Schlüsselwort (z. B. komplexe `allOf`/`oneOf`-Kombinationen). Fehler beim Grammar-Bau werden als klare Fehlermeldung durchgereicht und in Unit-/Modelltests abgesichert.

## Constitution- & Guardrail-Check

- [x] Schichten: `lm-text` → `lm-cli` → `lm-core`
- [x] Keine neue Third-Party-Dependency
- [x] Kein `unsafe`, kein `.unwrap()` im Produktivcode
- [x] `lm-tools/v1`-Contract additiv eingehalten
- [x] Englische CLI-Ausgaben, deutsche Codekommentare, DE+EN-Doku
