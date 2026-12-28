# Vault durchsuchen

> [English](search-vault.md) | Deutsch

Diese Anleitung zeigt, wie du mit `lm-vault` einen Markdown-Vault durchsuchst und die
Kapitel der Treffer lädst. Die Optionen stehen unter
[Befehle](../reference/commands_de.md#lm-vault), die maschinenlesbare Ausgabe unter
[JSON-Contract](../reference/json-contract_de.md).

## Voraussetzungen

`lm-vault search` und `lm-vault retrieve` brauchen kein GGUF-Modell. `lm-vault ask`
lädt bei Bedarf ein lokales GGUF-Modell für eine belegte Antwort aus den geladenen
Kapiteln (`lm-vault models` listet die verfügbaren Modelle). `lm-vault` liest den
Vault nur über den externen Server `md-mcp` aus
[md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher): Der Server
muss im `PATH` sein, und der Vault muss mit `md-indexer` indexiert sein. Der Server
öffnet den Index nur lesend. `search` und `ask --fts` funktionieren ohne Ollama;
`retrieve` und der Standard-Modus von `ask` brauchen für die Vektoren Ollama.

Richte den Vault einmal über die Umgebung oder pro Aufruf ein:

```sh
export LM_VAULT=/pfad/zu/vault
lm-vault search template
```

Ohne `--vault` und ohne `LM_VAULT` gilt das aktuelle Verzeichnis. `--db` verwendet
eine einzelne Indexdatei statt der des Vaults. Das Serverprogramm stellt `--server`
(Umgebung `LM_MD_MCP`) um, Standard ist `md-mcp`.

## Volltextsuche

`search` ist die schnelle Volltextsuche in der Syntax von FTS5. Begriffe mit
Sonderzeichen setze in Anführungszeichen, sonst meldet der Server einen Syntaxfehler:

```sh
lm-vault search '"C++" AND template'
lm-vault search kafka --limit 10
```

`--limit` (1 bis 100, Standard 20) begrenzt die Treffer; die Volltextsuche liefert
selbst höchstens 20 Treffer, ein höheres Limit bringt also keine mehr. Sie nennt nur
Dokumente, keine Kapitel. Ohne `--chapters` oder `--output` ist die Ausgabe eine
nummerierte Liste mit Dokumentname, Pfad und Ausschnitt; bei nichts Passendem steht
„No hits“ („Keine Treffer“).

## Hybride Suche

`retrieve` verbindet Volltext, Vektoren und Wissensgraph und braucht Ollama. Es nennt
die Kapitel der Treffer, nicht nur die Dokumente:

```sh
lm-vault retrieve 'Wie ist der Proxy konfiguriert?'
lm-vault retrieve proxy --scope-path docs/ --scope-tag howto
```

`--scope-path` und `--scope-tag` schränken die Suche ein und sind mehrfach gebbar;
`--mode <ID>` wählt einen Antwortmodus aus der Prompt-Sammlung von `md-indexer`.

## Kapitel laden

`--chapters` gibt die Kapitel der Treffer der Reihe nach auf stdout aus; `--output`
speichert sie in einer Markdown-Datei und lädt sie auch ohne `--chapters`:

```sh
lm-vault search template --chapters
lm-vault retrieve proxy --output /pfad/zu/out/proxy-kapitel.md
lm-vault search template --output /pfad/zu/out/result.md --force
```

Ein Kapitel beginnt bei einer Überschrift und enthält seine Unterkapitel. Bei `search`
bestimmt der Textausschnitt des Treffers das Kapitel. `retrieve` nennt die Überschrift;
tragen mehrere denselben Namen, etwa „Summary“ in einem Buch, entscheidet der
Ausschnitt.
Die Ausgabe beginnt mit „# Search results: …“ und leitet jedes Kapitel mit der Nummer
seines Treffers und seiner Quelle ein. Liefert kein Treffer ein Kapitel: „No chapters
found“ („Keine Kapitel gefunden“).

Beim Laden gelten Regeln; jede Abweichung ergibt einen Hinweis:

- Ein Kapitel länger als `--max-chars` (Standard 100000) wird ohne seine Unterkapitel
  geladen; hat es dann keine weitere Überschrift und ist trotzdem länger, wird es
  vollständig geladen. In Dokumenten mit wenigen Überschriften kann ein Kapitel daher
  das ganze Buch sein.
- Ein Kapitel, das schon in einem früheren Kapitel steht, kommt nicht noch einmal vor.
- Ein Treffer ohne zuzuordnendes Kapitel wird übersprungen.

Ohne `--json` erscheinen Hinweise als „note: …“ auf stderr; mit `--json` stehen sie
im Feld `warnings`.

## Fragen an den Vault stellen

`ask` lädt die Kapitel der obersten Treffer (Standard `--limit 5`) und lässt ein
lokales GGUF-Modell die Frage ausschließlich aus diesen Kapiteln beantworten –
inklusive wortwörtlich geprüfter Zitate mit Dokument- und Kapitelangabe:

```sh
lm-vault ask 'Wie ist der Proxy konfiguriert?'
lm-vault ask 'proxy timeout' --fts --to en
lm-vault ask 'Welche TLS-Version ist vorgeschrieben?' --scope-path docs/ --json
```

Nutze `--fts`, wenn kein Ollama läuft (`--fts` ist nicht mit `--scope-path`,
`--scope-tag` oder `--mode` kombinierbar). Liefert der Vault keine Treffer oder
Kapitel, antwortet `ask` sofort, ohne ein GGUF-Modell zu laden.

## Regeln zum Speichern

Die Ausgabedatei muss auf `.md` enden, und ihr Verzeichnis muss existieren; Ordner
legt `lm-vault` nicht an. Eine vorhandene Datei wird nur mit `--force` überschrieben.
Geschrieben wird erst über eine Nachbardatei `.lm-vault-*.part`, damit nie eine halbe
Datei zurückbleibt. Liefert das Laden kein Kapitel, wird nichts geschrieben, und ein
Hinweis sagt es. Vermeide den Vault selbst als Ausgabeverzeichnis: `md-indexer` würde
die Datei beim nächsten Lauf indexieren.

## In Skripten

Mit `--json` enthält `data` die Felder `query`, `results`, `chapters` (`null`, wenn
keine Kapitel geladen wurden) und `output` (`null`, wenn keine Kapitel gespeichert
wurden). Eine leere Anfrage endet mit `usage` (Exit-Code 2); ein Server, der nicht
startet, nicht antwortet oder scheitert, endet mit `external` (Exit-Code 6).
`--timeout` (Standard 300 Sekunden) begrenzt jede Antwort des Servers.