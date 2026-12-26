# Modelle verwalten

> [English](manage-models.md) | Deutsch

Diese Anleitung zeigt, wie du Modelle auflistest, lädst und einem Werkzeug ein eigenes
Modellverzeichnis oder eine einzelne Datei vorgibst. Den Katalog und die genauen
Auswahlregeln findest du in der [Referenz](../reference/models_de.md).

## Katalog prüfen

`lm-models list` zeigt jedes Katalogmodell mit Eignung für diese Hardware und dem Pfad
der besten vorhandenen Datei, die ins Speicherbudget passt, sonst `-`:

```sh
export LM_MODELS_DIR=/pfad/zu/gguf
lm-models list
lm-models list --models-dir /pfad/zu/gguf
```

Ohne `LM_MODELS_DIR` und ohne `--models-dir` zeigt `lm-models list` den Katalog trotzdem,
aber keine vorhandenen Dateien. „recommended“ („empfohlen“) steht am ersten Modell, das zur
Hardware passt, „suitable“ („geeignet“) an weiteren passenden, „not recommended“
(„nicht empfohlen“) an den übrigen.

Welches Modell die Werkzeuge tatsächlich verwenden würden, zeigt `lm-text models`
(analog `lm-log models`, `lm-db models`, `lm-git models`, `lm-route models`,
`lm-web models`):

```sh
lm-text models
```

## Modell herunterladen

Lege das Modellverzeichnis vorher an; `lm-models` legt es nicht an. Dann siehst du mit
`--dry-run` zuerst, welche Dateien geladen würden:

```sh
lm-models download --dry-run
lm-models download Qwen3-8B --quant Q4_K_M --dry-run
lm-models download Qwen3-8B --quant Q4_K_M
```

Ohne Namen nimmt `lm-models download` das für die Hardware empfohlene Modell. Ohne
`--quant` wählt es die Quantisierung nach denselben Regeln wie die Werkzeuge. Ein
`--quant`-Wert muss als ganzes Namenssegment vorkommen; Groß-/Kleinschreibung spielt
keine Rolle. Der Status in der Ausgabe ist `planned`, `downloaded` oder `present`.

Das Ziel ist `<Modellverzeichnis>/<klein geschriebener Katalogname>/`. Ein erneuter
Aufruf setzt einen abgebrochenen Download fort und prüft die Prüfsumme. Eine vorhandene
Datei mit anderem Inhalt bleibt unberührt; Details stehen unter
[Prüfung von Downloads](../explanation/security_de.md#prüfung-von-downloads).

## Eigenes Verzeichnis oder eigene Datei

`--models-dir` überschreibt `LM_MODELS_DIR`. Mit `--model` verwendest du genau eine
GGUF-Datei und umgehst die Auswahl; die Datei muss eine Chat-Vorlage haben:

```sh
LM_MODELS_DIR=/pfad/zu/gguf lm-text models
lm-text summarize bericht.txt --models-dir /pfad/zu/gguf
lm-text summarize bericht.txt --model /pfad/zu/gguf/mein-modell.gguf
```

Die Optionen gelten bei allen Werkzeugen. Siehe auch [Befehle](../reference/commands_de.md)
und [Modellauswahl](../explanation/model-selection_de.md).
