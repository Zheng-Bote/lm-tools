# Modellauswahl

> [English](model-selection.md) | Deutsch

Die Werkzeuge arbeiten mit lokalen GGUF-Modellen über `llama-cpp-2` (siehe
[ADR 0001](../adr/0001-inference-llama-cpp-2_de.md)). Diese Seite erklärt, warum die Auswahl so
aufgebaut ist. Die genauen Werte, die Rangfolge der Quantisierungen und die Regeln für
Dateinamen stehen in der [Referenz](../reference/models_de.md#auswahlregeln).

## Speicherbudget

Ein Teil des RAM bleibt für Betriebssystem und andere Programme frei. Deshalb rechnet die
Auswahl nur mit einem Bruchteil des erkannten RAM als Budget: auf Apple Silicon mit Metal
mit einem höheren Anteil als auf der CPU. Der Anteil und die Formel stehen in
[Hardware und Speicherbudget](../reference/models_de.md#hardware-und-speicherbudget).

Geprüft wird immer der Bedarf von Modell plus KV-Cache für den vollen Kontext, nicht nur
die Dateigröße. Ein Modell, das als Datei in den RAM passt, aber mit dem KV-Cache das
Budget überschreitet, wird nicht gewählt. Das schützt davor, dass das Modell beim Laden
oder während einer langen Antwort den Speicher überzieht.

## Rangfolge

Die Reihenfolge in `models.toml` ist die Qualitätsrangfolge. Von oben nach unten wird das
erste Modell genommen, das auf dieser Hardware vorgeschlagen ist und von dem eine Datei
vorhanden ist, die ins Budget passt. Auf Metal werden größere Modelle bevorzugt; fällt
eines aus, weil es fehlt oder zu groß ist, geht die Suche zum nächsten Katalogmodell.

Welche Modelle eine Hardware überhaupt vorschlägt, hängt vom hinterlegten Mindest-RAM ab.
Für die CPU fehlen bei den großen Modellen Mindestwerte; sie gelten dort als zu langsam
und werden übersprungen. Die Toleranz von 10 % auf den RAM-Wert steht in der
[Referenz](../reference/models_de.md#hardware-und-speicherbudget); sie fängt leicht
abweichende RAM-Meldungen ab.

`--model DATEI` umgeht die ganze Auswahl. Das ist für eigene oder nicht im Katalog
stehende Modelle gedacht. Die Datei muss eine Chat-Vorlage enthalten.

## Kontext und Aufteilen

Der KV-Cache wächst mit der Kontextlänge. Der Speicherbedarf eines Modells ist deshalb
Dateigröße plus `kv_kib_per_token` mal Kontext. Die Auswahl rechnet mit der vollen
Kontextgröße. Reicht der Kontext für einen langen Text nicht, teilen die Aufgaben den
Text verlustfrei in Stücke oder verdichten ihn in mehreren Runden; das ist im
[Laufzeitablauf](../arc42_de.md#6-laufzeitsicht) beschrieben.

## Quantisierung

Quantisierungen speichern die Gewichte mit weniger Bits und verkleinern damit die
Datei. Auf Metal hat das Modell nach der Auswahl eher Platz für Qualität, deshalb stehen
dort hohe Stufen wie `q8_0` vorn. Auf der CPU zählt Geschwindigkeit, deshalb stehen
kleinere Stufen wie `q4_k_m` vorn. Die genaue Reihenfolge je Hardware steht in
[Auswahlregeln](../reference/models_de.md#auswahlregeln).

Unbekannte Quantisierungsnamen werden nicht ausgeschlossen; sie landen hinter allen
bekannten Stufen. Dateien, deren Name hinter dem
Muster `base` enthält, gelten nicht als Chat-Modell und werden übersprungen.
`lm-models download` nutzt dieselbe Rangfolge für die
Dateiauswahl im Netz, damit geladen wird, was die Werkzeuge später auch wählen.

## Kein passendes Modell

Findet die Auswahl keine Datei, ist das ein Modellfehler. Der Text nennt die Zahl
geprüfter Dateien, das für die Hardware empfohlene Modell und `--model`. Der Befehl
`models` zeigt Hardware, Budget und alle gefundenen Modelle samt Auswahl. So sieht man, ob
das Verzeichnis oder das Modell fehlt. `lm-models list` zeigt den Katalog mit Eignung. Zu Multi-GPU siehe
[Bekannte Grenzen](../../README_de.md#bekannte-grenzen).
