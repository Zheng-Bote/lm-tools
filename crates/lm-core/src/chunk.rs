//! Verlustfreie Aufteilung langer Texte.

/// Trennstellen von grob nach fein: Absatz, Zeile, Satz, Wort.
const SEPARATORS: [&str; 4] = ["\n\n", "\n", ". ", " "];

/// Teilt `text` in Stücke von höchstens `max_tokens` Tokens.
///
/// Aneinandergehängt ergeben die Stücke wieder genau den Text. Getrennt wird
/// möglichst an Absätzen und nur wenn nötig feiner.
pub fn split(text: &str, max_tokens: usize, count: &dyn Fn(&str) -> usize) -> Vec<String> {
    let mut chunks = Vec::new();
    split_level(text, max_tokens.max(1), count, 0, &mut chunks);
    chunks
}

fn split_level(
    text: &str,
    max: usize,
    count: &dyn Fn(&str) -> usize,
    level: usize,
    chunks: &mut Vec<String>,
) {
    if text.is_empty() {
        return;
    }
    if count(text) <= max {
        chunks.push(text.to_owned());
        return;
    }
    let Some(separator) = SEPARATORS.get(level) else {
        halve(text, max, count, chunks);
        return;
    };

    let mut current = String::new();
    let mut used = 0;
    for piece in text.split_inclusive(separator) {
        let tokens = count(piece);
        if used + tokens > max && !current.is_empty() {
            chunks.push(std::mem::take(&mut current));
            used = 0;
        }
        if tokens > max {
            split_level(piece, max, count, level + 1, chunks);
        } else {
            current.push_str(piece);
            used += tokens;
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
}

/// Letzter Ausweg für überlange Zeichenketten ohne Trennstelle.
fn halve(text: &str, max: usize, count: &dyn Fn(&str) -> usize, chunks: &mut Vec<String>) {
    let middle = text.chars().count() / 2;
    if middle == 0 || count(text) <= max {
        chunks.push(text.to_owned());
        return;
    }
    let at = text
        .char_indices()
        .nth(middle)
        .map_or(text.len(), |(i, _)| i);
    halve(&text[..at], max, count, chunks);
    halve(&text[at..], max, count, chunks);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(text: &str) -> usize {
        text.chars().count()
    }

    #[test]
    fn keeps_short_text_whole() {
        assert_eq!(split("Kurz.", 10, &chars), ["Kurz."]);
        assert!(split("", 10, &chars).is_empty());
    }

    #[test]
    fn prefers_paragraphs() {
        assert_eq!(
            split("Erster Absatz\n\nZweiter Absatz", 16, &chars),
            ["Erster Absatz\n\n", "Zweiter Absatz"]
        );
    }

    #[test]
    fn is_lossless_and_within_limit() {
        let text = "Größe äöü. Zweiter Satz hier.\nNeue Zeile\n\n\nÜberlangeszusammengesetztesWort 🦀🦀🦀 Ende";
        for max in 1..40 {
            let chunks = split(text, max, &chars);
            assert_eq!(chunks.concat(), text, "max={max}");
            assert!(chunks.iter().all(|c| chars(c) <= max), "max={max}");
        }
    }
}
