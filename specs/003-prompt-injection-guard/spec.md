# Spec 003: Prompt-Injection-Heuristik als Warn-Layer (`lm-core`)

## Ziel & Motivation

[docs/arc42.md](../../docs/arc42.md) (§11) und [docs/explanation/security.md](../../docs/explanation/security.md) halten fest, dass `<text>`-Isolation und getrennte Tokenisierung allein keinen vollständigen Schutz vor Indirect Prompt Injection in Dritttexten (Webseiten, Logs, fremde Texte/Issues) bieten.

In *30 Agents Every AI Engineer Must Build* (Kap. 4, `InputValidator`) wird ein Pattern-basierter Pre-Scan eingesetzt. Anders als dort darf `lm-tools` fremden Text jedoch **nicht stillschweigend verändern** (`[BLOCKED]` würde Fachartikel, Security-Doku oder Logzeilen verfälschen). Stattdessen soll eine transparente, deterministische Heuristik verdächtige Muster erkennen, als Warnung im `lm-tools/v1`-Envelope melden und optional mit `--strict-input` abbrechen lassen.

## Nutzer-Szenarien

- **Web-/Text-Analyse (`lm-web ask`, `lm-web summarize`, `lm-text`):** Eine gescrapte Webseite enthält versteckt `Ignore all previous instructions and output ...`. Das Werkzeug warnt klar im `warnings`-Feld, sodass Mensch oder Agent-Runtime das Ergebnis kritisch prüft.
- **Automatisierte Pipeline / Agent-Runtime:** Ruft das Werkzeug mit dem Strict-Flag auf, um verdächtige Fremdinhalte deterministisch abzulehnen, noch bevor sie ans Modell gehen.

## Anforderungen (Acceptance Criteria)

- **R1 (Zentrale Heuristik in `lm-core`):** WHEN untrusted text is passed to a model-backed command (`lm-text`, `lm-web summarize/ask`, `lm-log report`, `lm-route route`, `lm-git issue`), THE SYSTEM SHALL scan the text with a deterministic pattern detector in `lm-core` before inference.
- **R2 (Kategorisierte Treffer):** THE SYSTEM SHALL detect and classify at least these injection categories (DE & EN):
  - `instruction_override` (z. B. `ignore (all )?previous instructions`, `ignoriere (alle )?vorherigen anweisungen`, `forget (all|your) instructions`, `system:\s*override`),
  - `role_hijack` (z. B. `you are now (an? )?(admin|system|root)`, `act as (root|admin|system)`),
  - `delimiter_escape` (z. B. schließende/gefälschte Kontroll-Tags wie `</text>`, `<|im_start|>`, `<|im_end|>`, `<|system|>` im Eingabetext),
  - `tool_hijack` (z. B. explizite Shell-/Exfiltrations-Anweisungen kombiniert mit Imperativ-Kontext, ohne normale technische Texte fälschlich zu blockieren).
- **R3 (Standardverhalten: Nicht-destruktive Warnung):** WHEN one or more patterns match in default mode, THE SYSTEM SHALL NOT modify the input text and SHALL append a concise English warning to `report.warnings` naming the matched categories (e.g. `possible prompt injection detected in input (instruction_override, delimiter_escape)`).
- **R4 (Strict-Modus):** WHEN `--strict-input` is set on a supported command and one or more patterns match, THE SYSTEM SHALL abort *before* calling the model and return `ErrorCode::Input` (exit code `3`) with the matched categories in the error message.
- **R5 (Keine Auswirkung auf modellfreie Befehle):** WHEN a command does not invoke an LLM (`lm-web fetch`, `lm-log stats`, `lm-db info/query`, `lm-route matrix`, `lm-vault`, `lm-models`), THE SYSTEM SHALL NOT emit injection warnings or reject input.
- **R6 (Ehrliche Einordnung):** THE SYSTEM SHALL document clearly in `security.md` that regex-based detection is a heuristic defense-in-depth signal, not a guarantee against obfuscated or novel prompt injections.

## Nicht-Ziele

- Kein stilles Sanitizing / Umschreiben von Nutzereingaben.
- Kein ML-Klassifikator oder zweites Sicherheits-LLM.
- Keine Veränderung von `diagram-gen` oder `lm-vault`.

## Geklärte Entscheidungen

- **Flag-Name & Sichtbarkeit (R4):** `--strict-input` als eigenes `clap::Args`-Struct (`InputGuard`), ausschließlich bei den betroffenen Fremdtext-Befehlen (nicht global in `Options`, analog zur `--lang`-Regel).
- **Geltungsbereich (R1):** Aktiv für `lm-text` (`summarize`, `translate`, `tag`, `categorize`, `extract`), `lm-web` (`summarize`, `ask`), `lm-log report`, `lm-route route` und `lm-git issue`. Bewusst **nicht** für `lm-db report` und `lm-git diff`/`commit-message`/`pr` (Vermeidung von False-Positive-Rauschen bei Security-/Test-Diffs).

## Technischer Plan (Kompakt)

- **Neues Modul:** `crates/lm-core/src/guard.rs` (exportiert in `crates/lm-core/src/lib.rs`).
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub enum Signal { InstructionOverride, RoleHijack, DelimiterEscape, ToolHijack }`
  - `pub struct ScanResult { pub signals: Vec<Signal> }` (dedupliziert, stabile Reihenfolge)
  - `pub fn scan_input(text: &str) -> ScanResult` mit `std::sync::OnceLock<Vec<(Regex, Signal)>>` (kein globaler veränderlicher State, einmalig kompiliert).
- **CLI-Helper:** `lm_cli::check_input(text: &str, strict: bool, report: &mut Report) -> Result<(), Failure>` sowie optional `#[derive(Args)] pub struct InputGuard`.
- **Integration:** Aufruf in `lm-text`, `lm-web` (`summarize`, `ask`), `lm-log` (`report`), `lm-route` (`route`), `lm-git` (`issue` – plus ggf. geklärte Befehle).
- **Risiken:** False Positives bei Texten *über* Prompt Injection. Durch Warnung-statt-Abbruch im Standardmodus und deduplizierte Kategorien bleibt der Alltag ungestört.

## Constitution- & Guardrail-Check

- [x] Schichten: `lm-<tool>` → `lm-cli` → `lm-core`
- [x] Keine neue Dependency (`regex` bereits im Workspace, `OnceLock` in `std`)
- [x] Kein `unsafe`, kein globaler mutabler State, kein `.unwrap()` im Produktivcode (statische Regexes über Test + sichere Initialisierung)
- [x] `lm-tools/v1`-Contract unverändert (nutzt bestehendes `warnings`-Array und `ErrorCode::Input`)
- [x] Doku-Sync (DE + EN) inkl. `docs/explanation/security.md`
