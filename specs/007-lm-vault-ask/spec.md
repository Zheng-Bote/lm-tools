# Spec 007: Quellen-geerdete Synthese über Vault-Kapitel (`lm-vault ask`)

## Ziel & Motivation

`lm-vault` sucht derzeit Dokumente (`search`) und Kapitel (`retrieve`) über den externen MCP-Server `md-mcp` und lädt die Trefferkapitel als Markdown. Die eigentliche Synthese einer Antwort aus diesen Kapiteln muss der Nutzer bislang manuell oder über ein externes Modell durchführen.

*30 Agents Every AI Engineer Must Build* (Kap. 6 – Knowledge Retrieval Agent, plus Befunde aus `LLM_COMPARISON_SUMMARY.md`) zeigt, dass RAG-Qualität vor allem von **strikter Quellenbindung und expliziter Unsicherheits-Signalisierung (Epistemic Self-Assessment)** abhängt. `lm-web ask` ([crates/lm-web/src/ask.rs](../../crates/lm-web/src/ask.rs)) hat dafür bereits einen erstklassigen Mechanismus: Jede Antwort muss wörtliche Zitate aus dem Quelltext liefern; erfundene Zitate werden deterministisch verworfen und als Warnung gemeldet.

`lm-vault ask <QUESTION>` kombiniert `retrieve` (inkl. Kapitel-Laden) mit genau dieser verifizierten lokalen GGUF-Synthese – vollständig offline.

> **Wichtiger Architektur-Hinweis:** [ADR 0003](../../docs/adr/0003-vault-search-via-md-mcp.md) legt derzeit fest, dass `lm-vault` *kein* GGUF-Modell lädt und nicht direkt von `lm-core` abhängt. Dieses Feature berührt diese Entscheidung direkt und erfordert vor der Umsetzung eine ausdrückliche menschliche Freigabe (Aktualisierung von ADR 0003 oder neue ADR bzw. Entscheidung für die Pipeline-Variante).

## Nutzer-Szenarien

- **Wissensarbeit / Entwickler:** Fragt `lm-vault ask "Wie funktioniert der Prüfschutz in lm-web?"` und erhält eine kurze, lokal erzeugte Antwort mit wörtlichen, maschinell geprüften Zitaten samt Dateipfad und Kapitelüberschrift – oder die ehrliche Aussage, dass der Vault keinen Beleg enthält.
- **Agent-Runtime:** Nutzt `lm-vault ask --json` und erhält strukturierte Quellenbelege (`quotes` mit `path` + `heading`) sowie `found: true|false` und eventuelle `warnings` bei verworfenen Antworten.

## Anforderungen (Acceptance Criteria)

- **R1 (Retrieval + Kapitel-Laden + optional `--fts`):** WHEN a user runs `lm-vault ask <QUESTION>` (mit den bestehenden `retrieve`-Optionen `--scope-path`, `--scope-tag`, `--mode`, `--limit`, `--max-chars` sowie `--to <de|en>` und optional `--fts`), THE SYSTEM SHALL retrieve matching hits via `md-mcp` (`vault_retrieve` standardmäßig; bei `--fts` stattdessen `vault_search` ohne Ollama, wobei `--scope-path`/`--scope-tag`/`--mode` per `conflicts_with` ausgeschlossen sind), load their chapters in hit order (mit identischer Deduplizierung und Kürzungswarnungen wie `retrieve --chapters`), and synthesize an answer from those chapters only. `lm-vault` erhält zudem den Standard-Subcommand `models`.
- **R2 (Wörtliche Zitatprüfung):** WHEN the local model answers the question, THE SYSTEM SHALL require verbatim quotes from the loaded chapters and deterministically verify every quote against the chapter text (gleiche normalisierte Wort-Prüfung wie in `lm-web ask`), discarding answers without at least one verified quote.
- **R3 (Quellen-Zuordnung je Zitat):** FOR EACH verified quote, THE SYSTEM SHALL attach its source metadata (`path`, `heading`, `result` index) in both plain-text and `--json` output.
- **R4 (Epistemische Ehrlichkeit / Kein Fund):** WHEN no chapter contains verifiable evidence for the question (oder `retrieve` keine Treffer liefert), THE SYSTEM SHALL return `found: false`, `answer: null`, `quotes: []` (ohne Modell-Laden bei 0 Treffern!) statt aus dem Modellgedächtnis zu antworten.
- **R5 (Gemeinsamer Kern ohne Tool-Querabhängigkeit):** THE SYSTEM SHALL extract the reusable grounded-QA / verbatim-quote logic from `lm-web` into `lm-core::tasks::grounded_qa` (o. ä.), so that `lm-web` and `lm-vault` remain strictly independent sibling crates.
- **R6 (Kein Overhead für `search`/`retrieve`):** WHEN a user runs `lm-vault search` or `lm-vault retrieve`, THE SYSTEM SHALL NOT load a GGUF model (weiterhin sofort ohne `LM_MODELS_DIR` nutzbar).
- **R7 (JSON-Contract):** WHEN `--json` is set, `lm-vault ask` SHALL emit a `lm-tools/v1` envelope with `command: "ask"`, `data: { "question", "found", "answer", "quotes": [{ "quote", "path", "heading", "result" }], "sources": [...] }`, and `meta.model` populated when the model ran.

## Nicht-Ziele

- Keine Nutzung von `vault_ask` auf dem `md-mcp`-Server (bleibt bewusst außer Scope, da die Synthese über das eigene lokale GGUF-Modell mit Zitatprüfung läuft).
- Kein Schreibzugriff auf den Vault oder den `md-indexer`-Index.
- Keine Multi-Hop-Agentenschleife (v1 macht einen deterministischen Retrieve-Pass + verifizierte Synthese).

## Geklärte Entscheidungen

- **Modell in `lm-vault` (Option a):** `lm-vault` erhält `ask` und `models`; [ADR 0006](../../docs/adr/0006-lm-vault-local-synthesis.md) (DE + EN, Status `proposed`, erweitert [ADR 0003](../../docs/adr/0003-vault-search-via-md-mcp.md)) ist vor Implementierungsstart menschlich freizugeben (`search` und `retrieve` bleiben weiterhin komplett modellfrei).
- **Ollama-freier Fallback (`--fts`):** `lm-vault ask --fts <QUESTION>` nutzt `vault_search` (FTS5) statt `vault_retrieve` und ermöglicht damit Vault-Q&A auch ohne laufendes Ollama.

## Technischer Plan (Kompakt)

- **Refactoring in `lm-core`:** Extraktion der Zitatprüfung und Chunk-Synthese aus `crates/lm-web/src/ask.rs` in `crates/lm-core/src/tasks/ask.rs` (generisch über `Source { label, text }` oder einfachen Text + Herkunftszuordnung). `lm-web/src/ask.rs` wird ein dünner Wrapper um `lm_core::tasks::ask` (alle bestehenden `lm-web`-Tests bleiben 100 % grün).
- **Erweiterung `crates/lm-vault`:**
  - `Cargo.toml`: `lm-core.workspace = true`.
  - `crates/lm-vault/src/ask.rs`: Übergibt geladene `Loaded`-Kapitel (via `vault::retrieve` oder bei `--fts` via `vault::search`) an `lm_core::tasks::ask`, ordnet verifizierte Zitate ihren `Loaded`-Einträgen (`path`, `heading`, `result`) zu.
  - `crates/lm-vault/src/main.rs`: Neue Subcommands `Ask` (mit `--fts`, `--to`) und `Models`; nutzt `load_engine()` erst, wenn mindestens 1 Kapitel geladen wurde.
- **Keine neuen Abhängigkeiten.**

## Constitution- & Guardrail-Check

- [x] Schichten: `lm-vault` → `lm-cli` → `lm-core`, `lm-web` → `lm-cli` → `lm-core` (keine Querabhängigkeit)
- [x] Keine neue Third-Party-Dependency
- [ ] **Vor Implementierung:** [ADR 0006](../../docs/adr/0006-lm-vault-local-synthesis.md) (DE + EN, Erweiterung von ADR 0003) menschlich auf `accepted`/`angenommen` setzen
- [x] `md-mcp` bleibt read-only und wird ohne Shell gestartet
- [x] Kein `unsafe`, kein `.unwrap()` im Produktivcode
