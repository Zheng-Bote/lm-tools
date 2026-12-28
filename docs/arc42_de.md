# lm-tools: arc42-Architekturdokumentation

> [English](arc42.md) | Deutsch

Stand: 2026-12-28, Commit `58faba2`. Die Diagramme sind auf Englisch beschriftet; die
Erklärungen stehen hier. Einzelheiten zu Befehlen, Modellen und Sicherheit stehen in den
verlinkten Seiten.

## 1. Einführung und Ziele

`lm-tools` ist eine Sammlung von zehn Kommandozeilenwerkzeugen in Rust; neun `lm-*`-Werkzeuge
arbeiten mit lokalen GGUF-Sprachmodellen (mit modellfreien Befehlen, wo keine Inferenz
nötig ist), und `diagram-gen` steht für sich und zeichnet Gantt- und Swimlane-Diagramme.
Die Werkzeuge decken Texte, Logs, SQLite-Datenbanken, Git/GitHub, Modellverwaltung,
Prompt-Routing, Webseiten, Markdown-Vault-Suche/-Synthese und lokale Policy-Audits ab.
Sie sind primär für macOS (Apple Silicon, Metal) gedacht, sekundär für Linux (CPU);
Deutsch und Englisch werden unterstützt.

Die wichtigsten Anforderungen:

- Modellverzeichnis per Parameter oder Umgebung, Deutsch und Englisch, Auswahl nach
  Hardware, RAM und vorhandenen Dateien, optionaler Downloader.
- Texte zusammenfassen, übersetzen, verschlagworten (höchstens fünf), kategorisieren
  und schemakonformes JSON extrahieren.
- Logs zählen, gruppieren, Zeitfenster-Anomalien erkennen und mit Zahlenprüfung berichten;
  SQLite lesend untersuchen (mit optionaler Spalten-Statistik), abfragen und beschreiben;
  GitHub über `git` und `gh`; Prompts lokal einem Agenten zuordnen (mit optionalem
  Regex-Fast-Path und `--explain`).
- Einen indexierten Markdown-Vault durchsuchen, die Kapitel der Treffer laden und
  belegte Antworten mit Wortlaut-Zitaten erzeugen (`lm-vault`, GGUF-Modell nur für `ask`).
- Dateien oder Code deterministisch gegen lokale TOML-Policies prüfen und optional lokal
  semantisch bewerten (`lm-audit`).
- Gantt- und Swimlane-Diagramme offline als SVG erzeugen (`diagram-gen`, ohne Modell).
- Einheitliche maschinenlesbare Ausgabe über den JSON-Contract `lm-tools/v1` (außer `diagram-gen`).

Wichtige Qualitätsziele sind Sicherheit an den Vertrauensgrenzen (nur lesender
Datenbankzugriff, Adressschutz beim Webabruf, geprüfte Downloads), Korrektheit der
Ausgaben, klare Fehler mit stabilen Exit-Codes, leichte Wartbarkeit durch gemeinsame
Crates und Portabilität. Messwerte oder Benchmarks sind nicht dokumentiert und werden
hier nicht behauptet.

Stakeholder sind die Nutzer:innen der Werkzeuge, Entwickler:innen und der Eigentümer des
Repositorys.

## 2. Randbedingungen

**Technisch**

- Rust, Edition 2024, Workspace-Version `0.3.0`, Lizenz Apache-2.0, `publish = false`.
- Kein `unsafe`: Der Workspace-Lint setzt `unsafe_code = "forbid"`.
- Inferenz mit `llama-cpp-2` `=0.1.161`, auf macOS mit den Features `common` und
  `metal`, sonst mit `common` und `openmp` (siehe
  [ADR 0001](adr/0001-inference-llama-cpp-2_de.md)). Nur `lm-core::engine` kennt die
  Bibliothek; der Rest nutzt den Trait `Generator`.
- Lokale GGUF-Modelle, SQLite über `rusqlite` mit `bundled`, `hooks` und `limits`,
  HTML-Extraktion über `dom_smoothie` und `htmd`, Netzwerk über `ureq`, optionales
  JavaScript-Laden über `chromiumoxide`.
- Kein Dienst, keine Weboberfläche, keine OpenAPI-Schnittstelle. Die Schnittstelle ist
  die Kommandozeile und der JSON-Umschlag in
  [docs/contract/envelope.v1.schema.json](contract/envelope.v1.schema.json).
- Die Modellliste `crates/lm-core/src/models.toml`, die Routing-Matrix
  `crates/lm-route/src/routes.toml` und die Standard-Policies
  `crates/lm-audit/src/policies.toml` sind einkompiliert.
- Konfiguration über Umgebungsvariablen: `LM_MODELS_DIR`, `LM_ROUTES`, `LM_VAULT`,
  `LM_MD_MCP`, `LM_POLICIES`.
- `lm-vault` braucht den externen Server `md-mcp` aus
  [md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher) im `PATH`
  und einen mit `md-indexer` indexierten Vault; der Server öffnet den Index nur
  lesend. `search` und `ask --fts` funktionieren ohne Ollama; `retrieve` und der
  Standard-Modus von `ask` brauchen für die Vektoren Ollama. `ask` lädt bei Bedarf ein
  lokales GGUF-Modell ([ADR 0006](adr/0006-lm-vault-local-synthesis_de.md)).
- `cargo-deny` erlaubt eine Allowlist permissiver Lizenzen; MPL-2.0 ist nur für
  `cssparser`, `cssparser-macros`, `dtoa-short` und `selectors` (über `dom_smoothie` in
  `lm-web`) als Ausnahme eingetragen.

**Organisatorisch**

- Jede Seite gibt es auf Englisch (`<name>.md`) und auf Deutsch (`<name>_de.md`), Diagramme
  sind englisch. Es gibt keine Docs-Site und
  keine Versionierung der Dokumentation.
- Das Projekt nutzt kein sdd; es gibt keine Tech Specs oder PRDs. ADRs stehen in
  `docs/adr/`.
- Plattform-, Test- und Projektstatus (Linux, `gh`-Ersatz, PostgreSQL, Multi-GPU,
  `release-sbom`, Actions): siehe [Bekannte Grenzen](../README_de.md#bekannte-grenzen).

## 3. Kontextabgrenzung

Nutzer:innen rufen die CLI-Werkzeuge auf. Die Werkzeuge lesen und schreiben lokale
Dateien, laden Modelle von Hugging Face, verwalten GitHub über `git` und `gh`, rufen
Webseiten über HTTP oder Chromium ab und durchsuchen einen Markdown-Vault über den
Server `md-mcp`. Die Abgrenzung zeigt das D2-Diagramm:

![System context](architecture/00-system-context.svg)

Dieselben Beteiligten und Beziehungen aus Sicht des C4-System-Context:

![System context C4](architecture/structurizr/SystemContext.svg)

Legende des C4-Diagramms:

![C4 legend](architecture/structurizr/SystemContext-key.svg)

Das D2-Diagramm zeigt die Kanäle und Datenarten kompakt; das Structurizr-Diagramm trennt
Person, System in Scope und externe Systeme mit ihren Beziehungen und Technologien. Die
Beteiligten und Beziehungen sind in beiden Darstellungen gleich.

- **System in Scope:** `lm-tools` mit den neun `lm-*`-Werkzeugen `lm-text`, `lm-log`,
  `lm-db`, `lm-git`, `lm-models`, `lm-route`, `lm-web`, `lm-vault` und `lm-audit`. Auch
  `diagram-gen` gehört dazu, liest und schreibt aber nur lokale Dateien und fehlt deshalb
  in den Diagrammen.
- **Nutzer:** ein Mensch an der Kommandozeile oder ein Skript, das die Programme aufruft.
- **Lokale Dateien:** GGUF-Modelle im Modellverzeichnis, SQLite-Datenbanken (nur lesend),
  Logdateien, gescannte Quell-/Konfigurationsdateien und TOML-Policy-Dateien. `lm-models`
  schreibt heruntergeladene Modelle in das Modellverzeichnis.
- **Hugging Face:** einzige Downloadquelle für Katalogmodelle, immer über HTTPS.
- **GitHub:** `lm-git` ruft `git` und für Issues und Pull Requests `gh` als Kindprozesse
  auf; geschrieben wird nur mit `--create`, `--update` oder `push`.
- **Websites:** `lm-web` lädt Seiten ohne Browser über `ureq` oder mit `--js` über
  Chromium, im geschützten Modus immer durch einen Prüf-Proxy.
- **md-mcp:** externer Server aus
  [md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher), von `lm-vault`
  als Kindprozess gestartet; er öffnet den Markdown-Vault nur lesend. `retrieve` und der
  Standard-Modus von `ask` nutzen für die Vektoren Ollama; `search` und `ask --fts`
  funktionieren ohne Ollama.

Technische Schnittstellen: Dateipfade und stdin/stdout/stderr, JSON auf stdout, Aufrufe
von `git` und `gh`, JSON-RPC 2.0 über stdio zu `md-mcp`, HTTPS zu Hugging Face,
HTTP/HTTPS zu Webseiten und SQLite-Dateien.
Die Details der Webseiten-Sicherheit stehen unter
[lm-web Adressschutz](explanation/security_de.md#lm-web-adressschutz).

## 4. Lösungsstrategie

- **Gemeinsamer Kern, dünne Werkzeuge.** `lm-core` enthält Hardware-Erkennung,
  Modellkatalog, Auswahl, Inferenz, Aufteilen, Sprachen, gemeinsame Aufgaben (`summarize`,
  `classify`, `extract`, `ask`), Prompt-Injection-Vorprüfung (`guard`), Bericht-Zahlenprüfung
  (`verify`) und JSON-Contract. `lm-cli` bündelt Optionen, Eingabe, Guard-Prüfungen,
  Modellladen, Fehlerbehandlung und Ausgabe. Die neun `lm-*`-Crates setzen nur ihre
  Unterbefehle und werkzeugspezifischen Aufgaben um.
- **Vault über externen Server plus optionale lokale Synthese.** `lm-vault search` und
  `retrieve` laden kein Modell; der Server `md-mcp` sucht und liefert Dokumente nur
  lesend, und `lm-vault` wählt daraus die passenden Kapitel
  ([ADR 0003](adr/0003-vault-search-via-md-mcp_de.md)). `lm-vault ask` lädt bei Bedarf
  ein lokales GGUF-Modell über gemeinsames `lm-core::tasks::ask` (und antwortet bei 0
  Treffern/Kapiteln sofort ohne Modell)
  ([ADR 0006](adr/0006-lm-vault-local-synthesis_de.md)).
- **Zweistufiges Policy-Scanning.** `lm-audit` trennt deterministisches statisches Scannen
  (`rules`, `scan` ohne Modell, begrenztes `std::fs`-Traversal) von optionaler lokaler
  semantischer GGUF-Bewertung (`review`)
  ([ADR 0005](adr/0005-lm-audit-policy-scanner_de.md)).
- **Diagramme ohne den Kern.** `diagram-gen` hängt von keinem anderen Crate des Workspace
  ab, sein Binary enthält also kein llama.cpp. Es ersetzt ein Python-Programm und behält
  dessen Optionen, Exit-Codes und Ausgabe bei (ADR 0004).
- **Lokale Inferenz hinter einem Trait.** Der Trait `Generator` trennt die Aufgaben von
  `llama-cpp-2`; `LlamaEngine` ist die Implementierung. Aufgaben sind mit einem
  Ersatz-Generator ohne Modell testbar. Die gepinnte Version der Bibliothek steckt nur
  in `crates/lm-core/src/engine.rs`.
- **Ein Außenformat.** Jeder Aufruf mit `--json` schreibt genau einen Umschlag
  `lm-tools/v1`; neue `lm-*`-Werkzeuge definieren nur ihr `data` (ADR 0002).
- **Sicherheit an den Grenzen.** `lm-db` öffnet nur lesend und erlaubt nur lesende
  Anweisungen; `lm-web` prüft Adressen vor jeder Verbindung und nutzt für Chromium einen
  Prüf-Proxy; `lm-models` prüft Dateinamen, Größen und SHA-256; Prompts behandeln
  Nutzertext als Daten. Details unter [Sicherheit](explanation/security_de.md).
- **Offline-fähige Dokumentation.** Diagramme sind gerenderte SVGs ohne externe
  Ressourcen; die Quellen liegen bei.

## 5. Bausteinsicht

Die Bausteine und Abhängigkeiten:

![Crates and dependencies](architecture/01-crates-and-dependencies.svg)

- Alle neun `lm-*`-Crates der Werkzeuge hängen an `lm-cli` und an `lm-core`; `lm-cli`
  hängt an `lm-core`. Die gemeinsamen Crates sind grün, Laufzeitabhängigkeiten gestrichelt.
- `lm-core` nutzt `llama-cpp-2` für die Inferenz; nur dieses Crate bindet die
  C++-Bibliothek ein. `lm-db` nutzt `rusqlite`, `lm-web` nutzt `chromiumoxide`,
  `dom_smoothie`/`htmd` und `ureq`, `lm-models` nutzt `ureq`, `lm-git` ruft `git` und
  `gh` als Prozesse auf, `lm-vault` spricht über stdio mit dem Server `md-mcp`, und
  `lm-audit` durchläuft lokale Dateien mit begrenztem `std::fs` sowie `regex`/`toml`.
- Jedes `lm-*`-Crate setzt seine eigenen Unterbefehle und Fachmodule um und teilt sich
  den `Cli`-Rahmen aus `lm-cli` sowie gemeinsame Inferenz- und Prüfmodule aus `lm-core`.
- `diagram-gen` steht für sich und fehlt im Diagramm. Es nutzt nur `clap`, `serde_json`
  und `tempfile`.
- Die Diagramme 02 und 03 in §6 zeigen die Abläufe; die genauen Optionen stehen in
  [Befehle](reference/commands_de.md), die Modellregeln in [Modelle](reference/models_de.md).

**Bausteine im Einzelnen**

| Baustein | Verantwortung |
| :--- | :--- |
| `lm-core::hardware` | RAM, Kerne, Metal/CPU erkennen, Speicherbudget berechnen, freien Platz ermitteln |
| `lm-core::catalog`, `lm-core::select` | Eingebauter Katalog, Eignung, GGUF-Suche, geteilte Dateien, Modell- und Quantisierungswahl |
| `lm-core::engine` | Chat-Vorlage, Prompt-Bau, Kontextprüfung, llama.cpp, JSON-Grammatik, Denkblock entfernen |
| `lm-core::chunk`, `lm-core::tasks`, `lm-core::language` | Verlustfreie Aufteilung, Budgets, `summarize`, `classify` (inkl. `--explain`), `extract`, `ask`, Spracherkennung |
| `lm-core::guard`, `lm-core::verify` | Deterministische Prompt-Injection-Heuristik und DE/EN-Zahlenprüfung für Berichte |
| `lm-core::contract` | Envelope, Fehlercodes, Exit-Codes, Meta-Daten |
| `lm-cli` | Globale Optionen, `Cli`-Trait, Ausführung, stdin/Datei lesen, `InputGuard`/`check_input`, Sprache erkennen, Modell laden, `models`-Ausgabe, Prompt-Eval-Regressionssuite (`tests/eval.rs`) |
| `lm-text` | Aufgaben `tag` und `translate`; Unterbefehle für Texte (`summarize`, `translate`, `tag`, `categorize`, `extract`) |
| `lm-log` | Log-Zerlegung (`parse`), Gruppierung, Zeitfenster-Anomalien (`anomaly`), geprüfter Bericht (`report`) |
| `lm-db` | Lesender SQLite-Zugriff und Spalten-Statistik (`database`), SQL-Übersetzung und geprüfter Bericht (`ask`) |
| `lm-git` | Git-/gh-Aufrufe (`repo`), Entwürfe für Commit, PR und Issue (`draft`) |
| `lm-models` | Katalogliste, Download-Auswahl und Hugging-Face-Zugriff (`hub`) |
| `lm-route` | Routing-Matrix und optionaler Regex-Fast-Path (`matrix`), Zuordnung über `lm-core::tasks::classify` |
| `lm-web` | Adressprüfung (`address`), HTTP (`http`), Chromium (`browser`), Prüf-Proxy (`proxy`), Extraktion (`extract`), dünner `ask`-Wrapper |
| `lm-vault` | MCP-Client (`mcp`), Suche und Treffer-Laden (`vault`), Kapitel-Zuordnung (`chapter`), quellen-geerdete Vault-Synthese (`ask`) |
| `lm-audit` | Policy-Loader (`policy`, einkompiliertes `policies.toml`), begrenzter statischer Scanner (`scan`), lokales semantisches Review (`review`) |
| `diagram-gen` | JSON und Pipe-Kurzsyntax (`parser`), Daten und Dauern (`date`), Zeichnen (`gantt`, `swimlane`, `svg`) |

Der Ablauf Laden, Hauptinhalt, Markdown in `lm-web` stammt aus dem Projekt
Zheng-Bote/mcp-web-fetcher; der von `lm-vault` genutzte Server `md-mcp`
stammt aus dem Projekt Zheng-Bote/md_indexer-searcher.

## 6. Laufzeitsicht

### Textaufgaben und Modellauswahl

![Text task flow](architecture/02-text-task-flow.svg)

- Textaufgaben lesen eine Datei oder stdin. `lm-cli` prüft UTF-8, lehnt leeren Text ab,
  bestimmt die Sprache, wenn `--lang` fehlt, und führt die deterministische
  Prompt-Injection-Vorprüfung aus (`lm-core::guard`, meldet standardmäßig `warnings` oder
  lehnt mit `--strict-input` und Exit-Code 3 ab).
- Braucht ein Befehl kein Modell, geht er direkt zur Ausgabe: `models` bei allen
  `lm-*`-Werkzeugen außer `lm-models`, `lm-models list` und `download`, `lm-log stats`,
  `lm-db info` und `query`, `lm-web fetch`, `lm-route matrix` (sowie `route` bei
  eindeutigem eigenem Regex-`patterns`-Treffer), `lm-vault search` und `retrieve` (sowie
  `ask` bei 0 Treffern/Kapiteln), `lm-audit rules` und `scan` sowie `lm-git branch-create`,
  `branch-delete`, `push` und `pull`.
- Sonst wird Hardware erkannt, das Modellverzeichnis rekursiv durchsucht und das erste
  passende Katalogmodell im Budget gewählt; `--model` umgeht die Auswahl. Fehler enden im
  Fehlerpfad mit `error.code` und Exit-Code.
- Die Engine lädt das Modell, prüft die Chat-Vorlage und legt die Kontextgröße fest.
  Lange Texte werden verlustfrei aufgeteilt oder verdichtet, dann erzeugt das Modell die
  Antwort. Nachprüfungen kontrollieren Wortlaut-Zitate (`lm-web ask`, `lm-vault ask`)
  und genannte Zahlen (`lm-log report`, `lm-db report`) deterministisch.
- Jeder Erfolg und jeder Fehler endet in einem Ausgabepfad: Klartext oder ein JSON-Objekt
  mit `warnings`, `meta` und Exit-Code. Details: [JSON-Contract](reference/json-contract_de.md).

### Webseiten-Abruf und Adressschutz

![lm-web fetch and address protection](architecture/03-lm-web-fetch-and-address-protection.svg)

- Die Adressprüfung akzeptiert nur HTTP und HTTPS ohne Zugangsdaten und prüft ohne
  `--allow-local` alle aufgelösten IP-Adressen auf Öffentlichkeit.
- Der HTTP-Weg (`ureq`) nutzt im geschützten Modus einen Resolver, der jede Verbindung
  und jede Weiterleitung erneut prüft, und schaltet Umgebungsproxys ab.
- Der Chromium-Weg startet Chromium mit temporärem Profil und Sandbox. Ohne
  `--allow-local` läuft jede Anfrage des Browsers, auch für Skripte, Bilder und
  Weiterleitungen, durch einen lokalen Prüf-Proxy. Er prüft die aufgelösten Adressen und
  meldet bei Sperre `403`. Mit `--allow-local` entfällt der Proxy.
- Wird das Hauptdokument gesperrt, entsteht ein Weiterleitungsfehler; gesperrte
  Unterressourcen machen eine sonst erfolgreiche Seite nicht ungültig.
- Beide Wege enden in der Extraktion (Readability, `htmd`, Zeit- und Tiefenlimits) und
  dann in Markdown, Zusammenfassung oder Antwort. Einzelheiten:
  [Sicherheit](explanation/security_de.md#lm-web-adressschutz) und
  [Webseiten auswerten](how-to/analyze-web-pages_de.md).

## 7. Verteilung

`lm-tools` ist eine lokale Kommandozeilen-Sammlung, kein Server und kein Container. Die
zehn Programme werden aus dem Workspace gebaut und nach `~/.local/bin` (oder in ein
anderes `cargo install --root`) installiert. Es gibt keine Datenbankmigration und keinen
Deployment-Prozess.

Für macOS auf Apple Silicon baut `scripts/release/macos.sh` die Release-Dateien lokal aus dem
letzten Commit: die Programme mit Lizenztexten, je Programm eine SBOM (CycloneDX und SPDX) und
Prüfsummen. Die Programme sind nur ad hoc signiert und nicht von Apple beglaubigt.

Laufzeitdaten liegen auf dem lokalen Rechner:

- das Modellverzeichnis aus `--models-dir` oder `LM_MODELS_DIR` mit GGUF-Dateien;
- heruntergeladene Modelle unter `<Modellverzeichnis>/<klein geschriebener Katalogname>/`;
- SQLite-Datenbanken, die `lm-db` nur lesend öffnet;
- Logdateien, die `lm-log` liest; Quell-/Konfigurationsdateien und TOML-Policy-Dateien,
  die `lm-audit` nur lesend öffnet; Webseiten werden nicht dauerhaft gespeichert;
- der Markdown-Vault, den `lm-vault` über `md-mcp` liest, der den Index nur lesend
  öffnet; `lm-vault` speichert nichts Eigenes außer der mit `--output` gegebenen
  Kapitel-Datei.

Die GitHub-Workflows unter `.github/workflows/` sind:

- `security.yml` bei Pull Requests, Pushes auf `main`, wöchentlich und manuell: Trivy
  (`vuln`, `secret`, `misconfig`), OSV-Scanner, `cargo-audit`, `cargo-deny` und
  `govulncheck` (nur bei `go.mod`); alle Actions sind auf Commit-SHAs gepinnt.
- `release-sbom.yml` bei veröffentlichten Releases: erzeugt CycloneDX- und
  SPDX-SBOMs mit Trivy in `.sbom/`, hängt die Dateien an das Release und prüft
  danach die CycloneDX-Datei auf HIGH/CRITICAL. SBOMs werden nie committet.

Beide Workflows bauen und testen das Projekt nicht, siehe
[Bekannte Grenzen](../README_de.md#bekannte-grenzen).

## 8. Querschnittliche Konzepte

**JSON-Contract und Fehler.** Alle Werkzeuge außer `diagram-gen` nutzen `lm-core::contract` über `lm-cli`.
Der Umschlag hat feste Felder, `data` ist je Befehl ein Objekt. Fehlercodes und
Exit-Codes sind stabil; Parameterfehler folgen mit `--json` ebenfalls dem Contract. Die
vollständige Beschreibung steht unter [JSON-Contract](reference/json-contract_de.md) und in
[ADR 0002](adr/0002-json-contract_de.md).

**Inferenz und Kontextbudget.** `LlamaEngine` prüft, dass die Datei existiert und eine
Chat-Vorlage hat. Metal nutzt 999 GPU-Schichten, die CPU 0; die Threadzahl folgt der
erkannten Kernzahl. Der Kontext ist `min(8192, n_ctx_train)`; `DEFAULT_CONTEXT` ist
8192. Enthält die Vorlage `enable_thinking`, wird ein leerer Denkblock angehängt; ein
führender Denkblock in der Antwort wird entfernt. Der Prompt besteht aus Systemnachricht
und Nutzernachricht; der Nutzertext wird zwischen `<text>` und `</text>` eingesetzt und
die Anweisung danach wiederholt. Die Teile werden getrennt tokenisiert, damit
Steuerzeichen im Nutzertext gewöhnlicher Text bleiben. Mit JSON-Schema wird eine
Grammatik erzeugt und mit gierigem Sampling verkettet. Zu lange Eingaben oder
abgeschnittene Antworten sind Fehler. Aufgaben rechnen mit 256 Tokens Reserve für
Vorlage und Anweisung; bleibt weniger als 128 Tokens für Eingabe, ist der Kontext zu
klein. Aufteilen ist verlustfrei an Absatz, Zeile, Satz, Wort und zuletzt an
Zeichenhälften.

**Sprachen.** Für gelesene Texte (`read_text`: `lm-text`, `lm-git issue`, `lm-route
route`) erkennt `whatlang` Deutsch oder Englisch aus einer Allowlist; ohne Buchstaben
wird Deutsch angenommen und eine Warnung ergänzt. `--lang` überschreibt die Erkennung.
`lm-web` setzt `meta.language` aus `--lang` oder der Erkennung des Seitentexts, ohne
Rückfall. `--lang` gibt es nur bei diesen Befehlen; die übrigen Werkzeuge lehnen es mit
Parameterfehler und Exit-Code 2 ab. Die Sprache von Berichten, Entwürfen und Übersetzungen
steuert `--to`. Die
Prompts sind englisch und nennen die gewünschte Sprache.

**Sicherheit.** Die Vertrauensgrenzen und Schutzmechanismen stehen in
[Sicherheit](explanation/security_de.md). Kurz: Nutzertext gilt als Daten und wird
vorab auf typische Prompt-Injection-Muster geprüft (`lm-core::guard`, optional
`--strict-input`), ein sicherer Schutz gegen Angriffe ist das jedoch nicht; `lm-db` ist
nur lesend; `lm-web` prüft Adressen vor jeder Verbindung; `lm-models` prüft Dateinamen,
Größe, Bereich und SHA-256; `lm-git` ruft Programme ohne Shell auf; `lm-vault` liest den
Vault nur lesend über `md-mcp` und prüft Zitate in `ask` wörtlich; `lm-audit` scannt nur
lesend mit begrenztem Traversal ohne Symlinks und Binär-/Großdateien; `lm-log report`
und `lm-db report` prüfen genannte Zahlen gegen die Prompt-Eingabe (`lm-core::verify`).

**Diagnose.** Fehler und Hinweise gehen ohne `--json` auf stderr, siehe
[JSON-Contract](reference/json-contract_de.md#umschlag). `--verbose` zeigt die Meldungen von llama.cpp; ohne die Option werden sie
unterdrückt. Downloadfortschritt erscheint nur im Terminal auf stderr. `meta` enthält
Modelldatei, Sprache und Dauer. Es werden keine eigenen Logdateien geschrieben.

**Modellauswahl.** Regeln und Zahlen stehen in [Modelle](reference/models_de.md), die
Begründung in [Modellauswahl](explanation/model-selection_de.md).

## 9. Architekturentscheidungen

| ADR | Status | Entscheidung |
| :--- | :--- | :--- |
| [ADR 0001](adr/0001-inference-llama-cpp-2_de.md) | angenommen, 2026-12-25 | Inferenz mit `llama-cpp-2`, GGUF, auf macOS mit `metal`, JSON über Grammatiken; Version exakt gepinnt, nur `engine.rs` kennt die API |
| [ADR 0002](adr/0002-json-contract_de.md) | angenommen, 2026-12-25 | Einheitlicher JSON-Umschlag `lm-tools/v1` für alle Werkzeuge, feste Fehlercodes und Exit-Codes, `data` je Befehl |
| [ADR 0003](adr/0003-vault-search-via-md-mcp_de.md) | angenommen, 2026-12-26 | `lm-vault` startet `md-mcp` als Kindprozess und nutzt dessen Suche über MCP per stdio; eigener kleiner Client, keine neue Abhängigkeit |
| [ADR 0004](adr/0004-diagram-gen-standalone-binary_de.md) | angenommen, 2026-12-27 | `diagram-gen` als eigenständiges Crate ohne `lm-core`; SVGs byteidentisch mit der Python-Version, ausgenommen von ADR 0002 |
| [ADR 0005](adr/0005-lm-audit-policy-scanner_de.md) | angenommen, 2026-12-28 | `lm-audit` als eigenständiges Crate mit deklarativen TOML-Policies, begrenztem statischem `scan` via `std::fs` und optionalem lokalem GGUF-`review` |
| [ADR 0006](adr/0006-lm-vault-local-synthesis_de.md) | angenommen, 2026-12-28 | `lm-vault ask` + `models` als Erweiterung von ADR 0003 mit lokaler On-Demand-Synthese über gemeinsames `lm-core::tasks::ask` und optionalem `--fts` ohne Ollama |

Weitere Festlegungen ergeben sich aus Code und Randbedingungen: kein Server, gemeinsame
Crates `lm-core` und `lm-cli`, lokale Dateien statt Datenbankdienst, nur lesender
SQLite-Zugriff, zurückgestelltes PostgreSQL und Multi-GPU.

## 10. Qualitätsanforderungen und Tests

| Qualitätsziel | Umsetzung und Prüfung |
| :--- | :--- |
| Sicherheit | Nur lesender Datenbankzugriff, Adressschutz, Prüf-Proxy, Download-Prüfsummen, `lm-core::guard`-Vorprüfung (`--strict-input`), begrenztes lesendes `lm-audit`-Traversal, `unsafe` verboten; Unit- und CLI-Tests |
| Korrektheit | JSON-Contract-Tests, verlustfreie Aufteilung, Wortlaut-Prüfung der Zitate bei `lm-web ask` und `lm-vault ask`, Zahlenprüfung in Berichten (`lm-core::verify`), Modellauswahltests mit Ersatz-Generator, deterministische Prompt-Eval-Regressionssuite (`tests/eval.rs`) |
| Nachvollziehbarkeit | Klare Fehlercodes und Exit-Codes, Warnungen, `meta`, `--verbose`; ADRs und arc42 |
| Wartbarkeit | Kleine Werkzeug-Crates, `Generator`-Trait, gemeinsame CLI, Tests ohne Modell möglich |
| Portabilität | Metal auf macOS ARM64, CPU sonst; Plattformstatus siehe [Bekannte Grenzen](../README_de.md#bekannte-grenzen) |

Lokale Prüfungen:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
LM_MODELS_DIR=/pfad/zu/gguf cargo test --release --workspace -- --ignored --test-threads=1
LM_MODELS_DIR=/pfad/zu/gguf cargo test --release -p lm-cli --test eval -- --ignored --nocapture
```

Tests mit echten Modellen und Chromium sind mit `#[ignore]` markiert. Der vierte
Befehl führt sie aus und braucht `LM_MODELS_DIR` und Chrome oder Chromium. Nur die
Modelltests laufen mit `--test model` vor `--`. Der fünfte Befehl startet die
deterministische Prompt-Evaluierungs- und Golden-Dataset-Regressionssuite
(`crates/lm-cli/tests/eval.rs` mit `tests/fixtures/eval/`), prüft konfigurierbare
Mindest-Pass-Raten pro Kategorie (`thresholds.json`) über Routing, Textaufgaben,
Quellen-Treue, Zahlen-Treue in Berichten und Prompt-Injection-Resistenz und
unterstützt optional `LM_EVAL_MODEL` sowie `LM_EVAL_OUT=<FILE>` für einen
maschinenlesbaren JSON-Bericht.

## 11. Risiken und technische Schulden

- **Plattform- und Projektgrenzen.** Linux ist ungetestet, GitHub wurde nur mit einem
  `gh`-Ersatz getestet, PostgreSQL und Multi-GPU sind zurückgestellt und CI baut/testet
  nicht; Details unter
  [Bekannte Grenzen](../README_de.md#bekannte-grenzen).
- **Nur eine geprüfte Umgebung.** Die Aussagen zur Laufzeit stützen sich auf eine
  geprüfte Umgebung; andere Hardware, Linux oder andere Modelle sind nicht abgedeckt.
- **Modellabhängige Tests standardmäßig übersprungen.** Die echten Modell- und
  Browsertests laufen nur mit `--ignored` und passender Umgebung.
- **Gepinnte, instabile Bibliothek.** `llama-cpp-2` 0.1.x garantiert keine stabile API;
  sie ist exakt gepinnt und nur in `engine.rs` gekapselt.
- **Prompt-Injection ist nicht gelöst.** Anweisungen in fremden Texten werden als Daten
  behandelt, ein sicherer Schutz ist das nicht. Ausgaben zu fremden Texten nicht
  ungeprüft weiterverarbeiten; `lm-db ask` kann die Frage falsch verstehen, `lm-web ask`
  kann ein Zitat an der Frage vorbeigehen.
- **Abhängigkeiten der Webauswertung.** `lm-web --js` braucht Chrome oder Chromium;
  Seiten mit Login oder Bot-Schutz gehen nicht; lange Seiten brauchen bei `ask` etwa eine
  halbe Minute. `--allow-local` schaltet den Adressschutz absichtlich ab.
- **Externe Vault-Abhängigkeiten.** `lm-vault` braucht den externen Server `md-mcp` im
  `PATH` und einen mit `md-indexer` indexierten Vault; `retrieve` und der Standard-Modus
  von `ask` brauchen für die Vektoren Ollama (`search` und `ask --fts` funktionieren ohne
  Ollama). Die Suchqualität hängt vom Index und vom Server ab.
- **Kleine Modelle.** Qualität der Zusammenfassungen, Tags, Berichte und SQL-Abfragen
  hängt vom lokalen Modell ab; das ist durch Regeln und Zitate abgefedert, nicht
  garantiert.

Offene Fragen für den Eigentümer: Linux-Build und -Test, echte `gh`-Tests, Entscheidung
zu PostgreSQL und Multi-GPU, Messwerte für Laufzeit und Speicherbedarf.

## 12. Glossar

| Begriff | Bedeutung |
| :--- | :--- |
| **GGUF** | Dateiformat für lokale Sprachmodelle, das `llama-cpp-2` lädt |
| **Quantisierung** | Kompression der Modellgewichte, etwa `Q4_K_M` oder `Q8_0`; kleiner heißt meist schneller, aber ungenauer |
| **KV-Cache** | Zwischenspeicher für den Kontext; wächst mit der Kontextlänge und wird im Speicherbudget mitgerechnet |
| **Metal / CPU** | Rechenwege: Metal auf macOS ARM64, sonst CPU |
| **Speicherbudget** | Anteil des RAM, den Modell und KV-Cache höchstens belegen sollen |
| **Kontext** | Tokenfenster des Modells; die Werkzeuge rechnen mit höchstens 8192 Tokens |
| **Umschlag / Envelope** | Das JSON-Objekt `lm-tools/v1` mit `contract`, `tool`, `status`, `data`, `error`, `warnings`, `meta` |
| **Route / Matrix** | Kategorie eines Prompts und zugeordneter Agent in `lm-route` |
| **Vault** | Verzeichnis mit Markdown-Dateien, indexiert mit `md-indexer`, durchsucht von `lm-vault` über den Server `md-mcp` |
| **Hauptinhalt** | Der von Readability erkannte Artikeltext einer Webseite; fällt er weg, wird die ganze Seite genommen |
| **Prüf-Proxy** | Lokaler Proxy zwischen Chromium und Netz, der jede Adresse vor der Verbindung prüft |
| **Chat-Vorlage** | Im Modell hinterlegte Vorlage für System- und Nutzernachrichten; ohne sie wird ein Modell nicht geladen |
