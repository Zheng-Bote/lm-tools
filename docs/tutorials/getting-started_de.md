# Erste Schritte

> [English](getting-started.md) | Deutsch

In diesem Tutorial installierst du die Werkzeuge, lädst ein Modell und fasst einen Text
zusammen. Der Ablauf ist für Apple Silicon mit Qwen3-8B Q4_K_M ausgelegt; die geprüfte
Umgebung und die bekannten Grenzen stehen unter
[Bekannte Grenzen](../../README_de.md#bekannte-grenzen).

## 1. Werkzeuge installieren

Installiere die acht Werkzeuge wie im [README unter Installation](../../README_de.md#installation)
beschrieben. Danach liegen sie in `~/.local/bin`; dieser Ordner muss im `PATH` sein.
Prüfe die Installation:

```sh
lm-text --version
```

## 2. Modellverzeichnis anlegen

Die Werkzeuge brauchen ein Verzeichnis für GGUF-Dateien. Lege es an und setze die
Umgebungsvariable:

```sh
mkdir -p /pfad/zu/gguf
export LM_MODELS_DIR=/pfad/zu/gguf
lm-models list
```

`lm-models list` zeigt den Katalog und für diese Hardware die Spalte „recommended“
(„empfohlen“), „suitable“ („geeignet“) oder „not recommended“ („nicht empfohlen“). Noch
steht in der Spalte für vorhandene Dateien überall `-`.

## 3. Modell laden

Lade Qwen3-8B in der Quantisierung `Q4_K_M`. Mit `--dry-run` siehst du zuerst, welche
Datei geladen würde:

```sh
lm-models download Qwen3-8B --quant Q4_K_M --dry-run
lm-models download Qwen3-8B --quant Q4_K_M
```

Der zweite Aufruf lädt die Datei von Hugging Face, prüft die Prüfsumme und meldet
„downloaded and verified“ („geladen und geprüft“). Ein abgebrochener Download wird beim
nächsten Aufruf fortgesetzt.
Der Ordner `/pfad/zu/gguf` muss schon existieren; `lm-models` legt ihn nicht an.

## 4. Auswahl prüfen

Prüfe, ob `lm-models` die Datei findet und welches Modell die Werkzeuge wählen würden:

```sh
lm-models list
lm-text models
```

`lm-models list` zeigt jetzt den Pfad der Datei. `lm-text models` zeigt Hardware, Budget,
gefundene Modelle und die Auswahl samt Begründung.

## 5. Ersten Text zusammenfassen

Lege eine Textdatei `bericht.txt` mit einigen Sätzen an, zum Beispiel einem kurzen
Absatz über einen Vorfall. Fasse sie zusammen:

```sh
lm-text summarize bericht.txt
```

Auf stdout erscheint eine Zusammenfassung in drei bis fünf Sätzen in der Sprache des
Textes. Ist der Text lang, teilt `lm-text` ihn automatisch auf und verdichtet ihn in
mehreren Runden. Ohne Datei liest der Befehl `stdin`:

```sh
cat bericht.txt | lm-text summarize
```

## Nächste Schritte

- [Modelle verwalten](../how-to/manage-models_de.md): Katalog, eigene Verzeichnisse,
  einzelne Modelldateien.
- [Texte bearbeiten](../how-to/process-text_de.md): übersetzen, verschlagworten,
  kategorisieren, routen.
- [Befehle](../reference/commands_de.md) und [JSON-Contract](../reference/json-contract_de.md):
  alle Optionen und die maschinenlesbare Ausgabe.
- [Modellauswahl](../explanation/model-selection_de.md): warum welches Modell gewählt wird.
- [Sicherheit](../explanation/security_de.md): Vertrauensgrenzen und Schutzmechanismen.
