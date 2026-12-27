# ADR 0004: diagram-gen als eigenständiges Rust-Binary

> [English](0004-diagram-gen-standalone-binary.md) | Deutsch

Status: angenommen, 2026-12-27

## Kontext

`diagram-gen` erzeugt Gantt- und Swimlane-Diagramme als SVG-Dateien aus JSON oder einer
kompakten Pipe-Kurzsyntax. Heute ist es ein Python-Skript im Projekt `agent-kit`. Es
braucht einen Python-Interpreter und findet seine Bibliothek über `AGENT_KIT_HOME` oder
feste Verzeichnisse. Daraus soll eine einzelne Datei werden, die ohne beides läuft.

`lm-tools` hat bereits einen Rust-Workspace, Prüfungen und Release-Archive. Das gemeinsame
Crate `lm-cli` hängt aber von `lm-core` ab, und `lm-core` bindet `llama-cpp-2` ein.
`diagram-gen` braucht weder ein Modell noch Inferenz.

## Entscheidung

- `diagram-gen` wird als Crate `crates/diagram-gen` in diesem Workspace nach Rust portiert.
- Das Crate hängt von keinem anderen Crate des Workspace ab, insbesondere nicht von
  `lm-cli` oder `lm-core`. Es nutzt nur `clap`, `serde_json` und `tempfile`, die der
  Workspace schon enthält. Die wenigen Datumsberechnungen sind selbst geschrieben.
- Es ersetzt die Python-Version: gleiche Optionen, gleiche Eingabeformate, gleiche
  Exit-Codes (`0` Erfolg, `1` Abweichung bei `--check`, `2` Fehler) und gleiche Felder bei
  `--json`.
- Bei gleicher gültiger Eingabe ist das SVG byteidentisch mit dem der Python-Version.
- [ADR 0002](0002-json-contract_de.md) gilt deshalb nicht für `diagram-gen`. Der Name ohne
  das Präfix `lm-` kennzeichnet diese Ausnahme.
- Meldungen sind wie bei den anderen Werkzeugen auf Englisch. Ihr Wortlaut gehört nicht
  zur Kompatibilität.

## Gründe

- `--check` vergleicht den vollständigen Text des SVG. Jede Abweichung würde vorhandene
  Diagramme als veraltet melden.
- Vorhandene Aufrufe in Skills und Skripten funktionieren unverändert weiter.
- Ohne `lm-core` bleibt das Binary klein, baut schnell und braucht keine C++-Toolchain.
- Es kommt keine neue Abhängigkeit in den Workspace.

## Verworfene Alternativen

- **Python mitliefern (PyInstaller, PyOxidizer):** groß und weiterhin mit
  Python-Laufzeit im Inneren.
- **`lm-cli` und den JSON-Contract nutzen:** bindet `llama-cpp-2` ein und bricht
  vorhandene Aufrufe durch andere Exit-Codes und Ausgaben.
- **`lm-cli` von `lm-core` trennen:** ändert alle Werkzeuge wegen eines einzigen.
- **Eigenes Repository:** passt thematisch besser, braucht aber eigene Prüfungen und
  Releases.

## Folgen

- Unter macOS ist das Binary eine einzelne Datei, die nur Systembibliotheken dynamisch
  bindet. Vollständig statisch geht es nur unter Linux mit einem `musl`-Target; das ist
  nicht Teil dieser Entscheidung.
- Die SVGs nennen Schriften weiterhin nur und betten sie nicht ein. Die Darstellung hängt
  vom Betrachter ab.
- Mit der Python-Version erzeugte Referenz-SVGs liegen als Testdaten bei. Zahlenformat,
  Textlänge in Unicode-Zeichen und Monatsarithmetik brauchen eigene Tests.
- `agent-kit` behält seine Python-Version. Werden beide in dasselbe Verzeichnis
  installiert, überschreibt das Binary das Skript. Änderungen an der Ausgabe müssen in
  beiden Versionen erfolgen.
- Nach `lm-vault` ist es das zweite Werkzeug in `lm-tools` ohne lokales Sprachmodell und
  das erste außerhalb des JSON-Contracts. README, Referenz und arc42 müssen das nennen.
