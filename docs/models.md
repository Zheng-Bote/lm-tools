# Rust-basierte CLI-Tools

## Ideen

ich möchte eine Kollektion von Rust-basierten CLI-Tools für macOS (primär) und Linux (sekundär) erstellen.
  Diese Tools sollen je nach Kategorie mehrere Funktionen abdecken (Bsp. Texte: Zusammenfassung, Übersetzung de/en vice versa,
  tagging, ...).

**Anforderungen**
  - Via Parameter soll der Pfad zu den verfügbaren Modellen angegeben werden können
  - Unterstützung Deutsch und Englisch
  - Modellauswahl nach Anforderung, gegebener System-Hardware, verfügbare Modelle
  - evtl. die Option, ein Modell nach (Programm-Empfehlung) herunter zu laden (separater Downloader?)
  - Multi-GPU-Support, wenn verfügbar


### Ideen

1. Texte
 - Zusammenfassung, 
 - Übersetzung de/en vice versa,
 - tagging (maximal 5)
 - Kategorisierung
 - ???

2. Logging
 - Zusammenfassung nach Kategorie
 - Reports
 - ???

3. Datenbanken
 
SQLite3, optional PostgreSQL
 - DB-Type, DB-Version, DB-Größe, ...
 - Select-Querries
 - Zusammenfassungen/Reports, ...

4. Github (via GH CLI)
 - create/update Issues + PRs
 - create/dete Feature-Branch
 - push/pull 
 - diff
 - ???

5. Prompt- & Agent-Router
 - basierend auf dem gegebenen Prompt erfolgt ein Routing (lokal) auf Basis einer Matrix (Sub-Agent, Agent, Kategorisierung (Architektur, leichte/komplexe Programmierung, Scripting, Shell-Exec, Review, ...))
 
6. weitere Ideen
 - ???

## Umgebung

- Sprache: Rust

- Bibliothen:
  - Candle (Hugging Face)
  - mistral.rs
  - llama-cpp-2

Plattform:
- macOS (Mac Studio M5 Max 64GB)
- Linux (i5 16GB + i5 64GB)


## mögliche Modelle nach Hardware und Einsatzzweck (Vorschläge, nicht bindend)

| Hardware | Aufgabe / Use Case | Empfohlenes Modell | Format & Quantisierung | RAM-Bedarf | Geeignete Einsatzzwecke |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Mac Studio M5 Max (64 GB)** *(Metal GPU)* | **Embeddings** | `BAAI/bge-m3` oder `Qwen/Qwen3-Embedding-0.6B` | Safetensors (`F16` / `F32`) | ~1,2 – 2,2 GB | Semantisches Routing, Multi-File-Code-RAG, hochpräzise Ähnlichkeitssuche (DE/EN) |
| **Mac Studio M5 Max (64 GB)** *(Metal GPU)* | **Kategorisierung, Sentiment, Extraktion & Reports** | `Qwen/Qwen3-8B` oder `Qwen/Qwen2.5-7B-Instruct` | GGUF (`Q4_K_M` oder `Q8_0`) | ~5,0 – 8,5 GB | Komplexes JSON-Tagging, Text-to-SQL, DB-Reports, Diff-/Log-Komprimierung (`distill`), lokale Zweitmeinung |
| **Mac Studio M5 Max (64 GB)** *(Metal GPU / oMLX)* | **Schweres Reasoning & Coding** *(optional via oMLX)* | `Qwen/Qwen3-32B` oder `Qwen/Qwen2.5-Coder-32B-Instruct` | MLX (`4-bit` / `6-bit`) | ~19 – 26 GB | Datenschutz-kritische Refactorings, komplexe Code-Reviews und große Kontexte ohne Cloud-Kosten |
| **i5 64 GB** *(CPU)* | **Embeddings** | `intfloat/multilingual-e5-base` | Safetensors (`F32`) | ~1,1 GB | Prompt-Routing, Doku-/Ticket-Suche, Clustering größerer Textmengen (DE/EN) |
| **i5 64 GB** *(CPU)* | **Kategorisierung, Sentiment, Extraktion & Reports** | `Qwen/Qwen3-4B` oder `Qwen/Qwen2.5-3B-Instruct` | GGUF (`Q4_K_M`) | ~2,2 – 2,6 GB | Strukturiertes Tagging (< 1.500 Zeichen), JSON-Extraktion, tägliche DB-Zusammenfassungen, Log-Filterung |
| **i5 64 GB** *(CPU)* | **Massendaten-Klassifizierung** *(Batch)* | `FacebookAI/xlm-roberta-base` *(Fine-Tuned)* | Safetensors (`F32`) | ~1,1 GB | Schnelles Sentiment- & Kategorie-Tagging für tausende DB-Zeilen pro Minute ohne Token-Generierung |
| **i5 16 GB** *(CPU, RAM-limitiert)* | **Embeddings** | `intfloat/multilingual-e5-small` | Safetensors (`F32` / `F16`) | ~0,25 – 0,45 GB | Sehr schnelles Prompt-Routing (< 15 ms), einfache Ähnlichkeits-Checks mit minimalem RAM-Fußabdruck |
| **i5 16 GB** *(CPU, RAM-limitiert)* | **Kategorisierung, Sentiment & kurzes Tagging** | `Qwen/Qwen3-1.7B` oder `Qwen/Qwen2.5-1.5B-Instruct` | GGUF (`Q4_K_M`) | ~1,0 – 1,2 GB | Schnelles Multi-Label-Tagging (< 1.500 Zeichen), Sentiment-Erkennung, kompakte JSON-Extraktion |
| **i5 16 GB** *(CPU, RAM-limitiert)* | **Reines Sentiment / fixe Klassen** *(Ultra-Fast)* | `cardiffnlp/twitter-xlm-roberta-base-sentiment-multilingual` | Safetensors (`F32`) | ~1,1 GB | Deterministisches Sentiment (DE/EN) im Single-Forward-Pass, wenn keine freie Textgenerierung nötig ist |

