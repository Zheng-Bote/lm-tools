# Spec 004: Erklärbares Routing (`--explain`) & deterministischer Fast-Path in `lm-route`

## Ziel & Motivation

`lm-route` ordnet Prompts lokal über ein GGUF-Modell einer Kategorie und einem Agenten zu und liefert aktuell nur `{"route": "...", "agent": "..."}`. Für automatisierte Orchestratoren (z. B. ZeroClaw oder Shell-Wrapper) fehlen zwei entscheidende Bausteine aus *30 Agents Every AI Engineer Must Build* (Kap. 4 Fast-Path-Routing & Kap. 12 `ExplainableAgent`):

1. **Konfidenz & Begründung (`--explain`):** Ein aufrufender Orchestrator muss erkennen können, ob die Zuordnung eindeutig (`high`) oder unsicher (`low`) ist und warum diese Route gewählt wurde, um bei niedriger Konfidenz gezielt zu eskalieren.
2. **Deterministischer Fast-Path:** Eindeutige Prompts (z. B. `git status`, `cargo test`, explizite Schlüsselwörter oder Regex-Muster in `routes.toml`) müssen kein 8B-Modell in den Speicher laden, wenn eine Regel in der Matrix bereits eindeutig greift.

`lm-route` bleibt dabei strikt empfehlend und führt weiterhin nichts aus.

## Nutzer-Szenarien

- **Agent-Orchestrator:** Ruft `lm-route route --explain --json` auf, erhält `confidence` (`high|medium|low`), `reason` und `source` (`rule|model`) und eskaliert bei `confidence == "low"` auf das stärkere Modell.
- **Entwickler in der Shell:** Definiert optionale `patterns` in seiner eigenen `routes.toml`, sodass häufige Shell-/Git-Prompts in Millisekunden ohne GGUF-Modell geroutet werden.

## Anforderungen (Acceptance Criteria)

- **R1 (`--explain`-Flag):** WHEN a user invokes `lm-route route --explain`, THE SYSTEM SHALL return, in addition to `route`, `agent`, and `source`, a `confidence` level (`high`, `medium`, `low`) and a brief English `reason` (max. 1–2 sentences).
- **R2 (Grammar-erzwungene Erklärung):** WHEN `--explain` is active and the LLM classifies the prompt, THE SYSTEM SHALL enforce a JSON schema with `category` (enum of matrix names), `confidence` (`enum: ["high", "medium", "low"]`), and `reason` (`string`, `maxLength: 300`).
- **R3 (Rückwärtskompatibilität & `source`):** WHEN `--explain` is NOT set, THE SYSTEM SHALL keep the existing plain-text format (`<agent> (<route>)`) and JSON `data` fields `route` and `agent`, plus the additive field `source` (`"rule"` | `"model"`).
- **R4 (Optionale Fast-Path-Regeln in `routes.toml`):** WHEN a `[[route]]` entry defines an optional `patterns = [...]` array of regex strings, THE SYSTEM SHALL validate all regexes when parsing the matrix (including `lm-route matrix`), failing with `ErrorCode::Input` (exit code `3`) on invalid regexes. Die eingebaute Standard-Matrix (`crates/lm-route/src/routes.toml`) bleibt ohne `patterns` (Fast-Path ist rein Opt-in über eine eigene Matrix).
- **R5 (Deterministische Auswertung vor Modell-Laden):** WHEN `lm-route route` runs and rules exist:
  - IF exactly one route's `patterns` matches the prompt, THE SYSTEM SHALL return that route immediately without loading a GGUF model (`meta.model: null`, `source: "rule"`, bei `--explain` zusätzlich `confidence: "high"` und `reason` mit dem getroffenen Muster).
  - IF zero routes match OR multiple routes match (Konflikt/Mehrdeutigkeit), THE SYSTEM SHALL fall back to LLM classification (`source: "model"`).
- **R6 (`--no-fast-path` / Nachvollziehbarkeit):** WHEN a user passes `--no-fast-path`, THE SYSTEM SHALL bypass regex rules and always invoke the model.
- **R7 (ReDoS-Schutz & Grenzen):** THE SYSTEM SHALL compile patterns with Rust's linear-time `regex` crate (keine Backtracking-Engines) und die Anzahl bzw. Länge der Muster pro Matrix sinnvoll begrenzen (z. B. max. 64 Patterns pro Route, max. 256 Zeichen pro Pattern).

## Nicht-Ziele

- Keine Ausführung des empfohlenen Agenten (`lm-route` bleibt rein beratend).
- Kein persistenter Prompt-Cache auf Platte (kein Zustand zwischen CLI-Aufrufen).
- Keine numerischen Logprob-Kalibrierungen aus `llama.cpp` in v1 (nur diskrete Stufen `high|medium|low` bzw. deterministisches `high` bei Regel-Treffer).

## Geklärte Entscheidungen

- **Standard-Matrix (R4):** Bleibt ohne `patterns` (Fast-Path rein Opt-in über eigene `routes.toml`).
- **JSON-Feld `source` (R3):** Immer im `data`-Objekt von `lm-route route` enthalten (`"rule"` oder `"model"`).
- **Sprache von `reason` (R1):** Immer Englisch (analog allen übrigen CLI-Metadaten, kein `--to`-Flag).

## Technischer Plan (Kompakt)

- **`lm-core::tasks::classify`:** Neue Funktion `run_explained(...) -> Result<Classification, TaskError>` (neben bestehendem `run(...)` für volle Abwärtskompatibilität):
  - `pub enum Confidence { High, Medium, Low }`
  - `pub struct Classification { pub category: String, pub confidence: Confidence, pub reason: String }`
  - JSON-Schema-Grammar erzwingt `category` ∈ Enum, `confidence` ∈ `["high", "medium", "low"]`, `reason` (maxLength 300).
- **`crates/lm-route/src/matrix.rs`:**
  - `Route` erhält `#[serde(default)] pub patterns: Vec<String>` (weiterhin `#[serde(deny_unknown_fields)]`).
  - Beim Parsen werden Regexes mit `regex::Regex::new` validiert (`CompiledRoute` oder `match_fast_path(&routes, prompt) -> FastPathMatch`).
  - `lm-route matrix` zeigt vorhandene Patterns an und validiert sie.
- **`crates/lm-route/src/main.rs`:**
  - `Command::Route` erhält `--explain` und `--no-fast-path`.
  - Ablauf: Matrix laden → Input lesen → (wenn nicht `--no-fast-path`) Fast-Path prüfen → bei eindeutigem Treffer direkt ausgeben, sonst `load_engine()` + `classify::run` / `classify::run_explained`.
- **Keine neuen Abhängigkeiten:** `regex` ist bereits Workspace-Dependency (in `crates/lm-route/Cargo.toml` aufnehmen).

## Constitution- & Guardrail-Check

- [x] Schichten: `lm-route` → `lm-cli` → `lm-core`
- [x] Keine neue Third-Party-Dependency (`regex` bereits im Workspace)
- [x] Kein `unsafe`, kein `.unwrap()` im Produktivcode
- [x] `lm-tools/v1`-Contract additiv eingehalten
- [x] `lm-route` führt weiterhin nichts aus
