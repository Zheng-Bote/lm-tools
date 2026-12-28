# ADR 0006: Lokale quellen-geerdete Synthese in `lm-vault` (`ask` und `models`)

> [English](0006-lm-vault-local-synthesis.md) | Deutsch

Status: vorgeschlagen, 2026-12-28

Erweitert: [ADR 0003](0003-vault-search-via-md-mcp_de.md)

## Kontext

Nach [ADR 0003](0003-vault-search-via-md-mcp_de.md) durchsucht `lm-vault` einen
indexierten Markdown-Vault über `md-mcp` (`vault_search`, `vault_retrieve`,
`vault_document`) und lädt die passenden Kapitel, ohne ein lokales Sprachmodell zu
verwenden. Wer eine Antwort aus diesen Kapiteln zusammenfassen lassen möchte, muss sie
bisher manuell lesen oder an ein anderes Werkzeug weitergeben.

Gleichzeitig implementiert `lm-web ask` bereits lokale, quellen-geerdete
Fragebeantwortung über nicht vertrauenswürdige Texte mit deterministischer
Wortlaut-Zitatprüfung, und `lm-vault` hängt bereits von `lm-cli` (und damit indirekt von
`lm-core`) ab. Ein eigener `ask`-Befehl in `lm-vault` ermöglicht durchgängiges
Offline-Vault-Q&A mit geprüften Quellenbelegen, während `md-mcp` strikt lesend bleibt.

## Entscheidung

- `lm-vault` wird um die Unterbefehle `ask` und `models` erweitert und erhält eine
  direkte Abhängigkeit auf `lm-core` (weiterhin innerhalb der Schichtung `lm-vault` →
  `lm-cli` → `lm-core`, ohne Abhängigkeit zu `lm-web`).
- Die Wortlaut-Zitatprüfung und stückweise Synthese aus `lm-web/src/ask.rs` wird in ein
  gemeinsames Task-Modul in `lm-core` (`lm_core::tasks::ask`) ausgelagert, das sowohl
  `lm-web` als auch `lm-vault` nutzen.
- `lm-vault ask <QUESTION>` holt Treffer über `md-mcp` (standardmäßig `vault_retrieve`,
  mit `--fts` ohne Ollama `vault_search`), lädt die Kapitel mit der bestehenden
  Kapitellogik und ruft das lokale GGUF-Modell nur auf, wenn mindestens ein Kapitel
  geladen wurde.
- Jede Antwort muss wörtliche, gegen die geladenen Kapitel geprüfte Zitate nennen; jedes
  geprüfte Zitat trägt `path`, `heading` und Trefferindex. Enthält kein Kapitel einen
  Beleg, meldet `ask` `found: false`, statt aus dem Modellgedächtnis zu antworten.
- `lm-vault search` und `lm-vault retrieve` bleiben strikt modellfrei und benötigen weder
  `LM_MODELS_DIR` noch eine GGUF-Datei.
- `vault_ask` auf `md-mcp` bleibt ungenutzt; die gesamte Synthese läuft lokal über
  `lm-core`.

## Gründe

- Das Auslagern in `lm-core` vermeidet doppelte Zitatprüfung zwischen `lm-web` und
  `lm-vault` und bewahrt die Unabhängigkeit der Werkzeug-Crates.
- Modellfreie `search`- und `retrieve`-Befehle erhalten die schnelle Vault-Suche ohne
  Modell-Ladezeit.
- `--fts` erlaubt `lm-vault ask` auch ohne laufendes Ollama.
- Da `lm-vault` bereits von `lm-cli` → `lm-core` abhängt, entsteht keine neue
  Third-Party-Abhängigkeit und kein zusätzliches `llama-cpp-2`-Linken.

## Verworfene Alternativen

- **`lm-vault` modellfrei lassen und in ein neues `lm-text ask` pipen:** verliert die
  strukturierte Zuordnung von Dateipfad, Überschrift und Trefferindex pro Kapitel, sofern
  kein eigenes Zwischenformat eingeführt wird.
- **An `vault_ask` von `md-mcp` delegieren:** umgeht die lokale GGUF-Auswahl,
  JSON-Grammar-Vorgaben und die deterministische Wortlaut-Zitatprüfung von `lm-tools`.

## Folgen

- Nach Freigabe und Umsetzung zählt `lm-vault` für `ask` und `models` zu den
  modellnutzenden `lm-*`-Werkzeugen; `README.md`, `README_de.md`, `docs/arc42.md`,
  `docs/arc42_de.md`, `docs/reference/commands*.md`, `docs/reference/json-contract*.md`
  und `docs/how-to/search-vault*.md` sind dann nachzuziehen.
- `lm-vault ask` ohne `--fts` benötigt gleichzeitig Ollama (für `md-mcp`-Vektoren) und
  ein lokales GGUF-Modell (für die Synthese), was den Spitzen-RAM-Bedarf erhöht; `--fts`
  entschärft dies, indem Ollama entfällt.
- Die Kernentscheidungen von [ADR 0003](0003-vault-search-via-md-mcp_de.md)
  (Kindprozess über stdio ohne Shell, lesender Index, eigener MCP-Client, eigene
  Kapitelzuordnung) bleiben unverändert bestehen.
