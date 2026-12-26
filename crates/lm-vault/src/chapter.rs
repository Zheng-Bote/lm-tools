//! Zerlegt Markdown in Kapitel und findet das Kapitel zu einem Treffer.
//!
//! Die Volltextsuche nennt nur Dokument und Textausschnitt, und Überschriften wie
//! „Summary“ kommen in Büchern mehrfach vor. Deshalb entscheidet der Ausschnitt.

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;

/// HTML-Tags und Linkziele stehen im Markdown, aber nicht immer im Ausschnitt.
static MARKUP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"</?[a-zA-Z][^>\n]*>|\]\([^)\n]*\)").expect("the expression is valid")
});

/// So viele Wörter in Folge gelten als Übereinstimmung.
const RUN: usize = 3;

#[derive(Debug, PartialEq, Eq)]
pub struct Chapter {
    /// `None` für den Text vor der ersten Überschrift.
    pub heading: Option<String>,
    level: usize,
    /// Text bis zur nächsten Überschrift gleich welcher Ebene.
    pub own: Range<usize>,
    /// Text mit allen Unterkapiteln.
    pub full: Range<usize>,
}

/// Alle Kapitel in der Reihenfolge des Dokuments, ohne Frontmatter.
pub fn chapters(markdown: &str) -> Vec<Chapter> {
    let start = frontmatter_end(markdown);
    let mut chapters = vec![Chapter {
        heading: None,
        level: usize::MAX,
        own: start..markdown.len(),
        full: start..markdown.len(),
    }];
    let mut fence: Option<(char, usize)> = None;
    let mut position = start;
    for line in markdown[start..].split_inclusive('\n') {
        let begin = position;
        position += line.len();
        // Ab vier Leerzeichen oder einem Tab ist es Code, keine Überschrift.
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent > 3 || line[indent..].starts_with('\t') {
            continue;
        }
        let line = line.trim();
        if let Some((mark, length)) = fence_mark(line) {
            match fence {
                None => fence = Some((mark, length)),
                Some((open, minimum))
                    if mark == open && length >= minimum && line.chars().all(|c| c == mark) =>
                {
                    fence = None;
                }
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if let Some((level, heading)) = parse_heading(line) {
            if let Some(previous) = chapters.last_mut() {
                previous.own.end = begin;
            }
            chapters.push(Chapter {
                heading: Some(heading.to_owned()),
                level,
                own: begin..markdown.len(),
                full: begin..markdown.len(),
            });
        }
    }
    for index in 0..chapters.len() {
        let level = chapters[index].level;
        if let Some(next) = chapters[index + 1..].iter().find(|c| c.level <= level) {
            chapters[index].full.end = next.full.start;
        }
    }
    chapters.retain(|chapter| !markdown[chapter.own.clone()].trim().is_empty());
    chapters
}

/// Sucht das Kapitel mit der Überschrift `section`; der Ausschnitt entscheidet bei
/// mehreren gleichen Namen und wenn keine Überschrift passt oder genannt ist.
pub fn find<'a>(
    chapters: &'a [Chapter],
    markdown: &str,
    section: Option<&str>,
    snippet: &str,
) -> Option<&'a Chapter> {
    let snippet = marked_words(snippet);
    let run = RUN.min(snippet.len());
    // Je Wortfolge des Ausschnitts: Enthält sie einen markierten Suchbegriff?
    let mut runs: HashMap<Vec<&str>, bool> = HashMap::new();
    if run > 0 {
        for window in snippet.windows(run) {
            let words = window.iter().map(|(word, _)| word.as_str()).collect();
            *runs.entry(words).or_default() |= window.iter().any(|(_, marked)| *marked);
        }
    }
    // Erst zählen die Stellen mit Suchbegriffen, denn ein Ausschnitt kann über
    // mehrere Kapitel reichen, dann alle Übereinstimmungen.
    let score = |chapter: &Chapter| {
        if run == 0 {
            return (0, 0);
        }
        let text = words(&markdown[chapter.own.clone()]);
        let text: Vec<&str> = text.iter().map(String::as_str).collect();
        let found: HashSet<&[&str]> = text
            .windows(run)
            .filter(|words| runs.contains_key(*words))
            .collect();
        let marked = found.iter().filter(|words| runs[**words]).count();
        (marked, found.len())
    };

    if let Some(section) = section.map(words).filter(|section| !section.is_empty()) {
        let named = chapters.iter().filter(|chapter| {
            chapter
                .heading
                .as_ref()
                .is_some_and(|heading| words(heading) == section)
        });
        if let Some((_, chapter)) = best(named, score) {
            return Some(chapter);
        }
    }
    best(chapters.iter(), score)
        .filter(|((_, found), _)| *found > 0)
        .map(|(_, chapter)| chapter)
}

/// Bei Gleichstand gewinnt das erste Kapitel.
fn best<'a>(
    chapters: impl Iterator<Item = &'a Chapter>,
    score: impl Fn(&Chapter) -> (usize, usize),
) -> Option<((usize, usize), &'a Chapter)> {
    chapters
        .map(|chapter| (score(chapter), chapter))
        .reduce(|best, next| if next.0 > best.0 { next } else { best })
}

fn words(text: &str) -> Vec<String> {
    MARKUP
        .replace_all(text, "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Wörter des Ausschnitts; `true` steht bei Suchbegriffen, die der Server mit
/// `<b>` markiert.
fn marked_words(snippet: &str) -> Vec<(String, bool)> {
    // Platzhalter, weil `words` alle Tags entfernt.
    const OPEN: char = '\u{E000}';
    const CLOSE: char = '\u{E001}';
    let text = snippet
        .replace("<b>", &OPEN.to_string())
        .replace("</b>", &CLOSE.to_string());
    let text = MARKUP.replace_all(&text, "");
    let mut result = Vec::new();
    let mut add = |text: &str, marked| {
        result.extend(words(text).into_iter().map(|word| (word, marked)));
    };
    for (index, part) in text.split(OPEN).enumerate() {
        match part.split_once(CLOSE) {
            Some((marked, rest)) if index > 0 => {
                add(marked, true);
                add(rest, false);
            }
            _ => add(part, false),
        }
    }
    result
}

fn frontmatter_end(markdown: &str) -> usize {
    let mut lines = markdown.split_inclusive('\n');
    let Some(first) = lines.next().filter(|line| line.trim_end() == "---") else {
        return 0;
    };
    let mut position = first.len();
    for line in lines {
        position += line.len();
        if line.trim_end() == "---" {
            return position;
        }
    }
    0
}

fn fence_mark(line: &str) -> Option<(char, usize)> {
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let length = line.chars().take_while(|c| *c == mark).count();
    // ```code``` in einer Zeile ist kein Block.
    let inline = mark == '`' && line[length..].contains('`');
    (length >= 3 && !inline).then_some((mark, length))
}

fn parse_heading(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches('#');
    let level = line.len() - rest.len();
    if !(1..=6).contains(&level) || !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    // Schließende # zählen nur nach einem Leerzeichen, sonst verlöre „C#“ sein Zeichen.
    let title = rest.trim_end().trim_end_matches('#');
    let title = if title.is_empty() || title.ends_with([' ', '\t']) {
        title
    } else {
        rest
    };
    Some((level, title.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOK: &str = "---\n# kein Kapitel\ntitle: x\n---\nVorwort zum Buch\n\n# Buch\n\n## Eins\nText eins\n\n### Summary\nDas erste Fazit steht hier\n\n## Zwei\n```sh\n# Kommentar\n```\n### Summary\nDas zweite <a id=\"x\"></a>Fazit [steht](#ziel) dort\n";

    fn heading(chapter: &Chapter) -> Option<&str> {
        chapter.heading.as_deref()
    }

    #[test]
    fn splits_without_frontmatter_and_code() {
        let chapters = chapters(BOOK);
        let headings: Vec<_> = chapters.iter().map(heading).collect();
        assert_eq!(
            headings,
            [
                None,
                Some("Buch"),
                Some("Eins"),
                Some("Summary"),
                Some("Zwei"),
                Some("Summary")
            ]
        );
        assert_eq!(BOOK[chapters[0].full.clone()].trim(), "Vorwort zum Buch");
        assert!(BOOK[chapters[1].full.clone()].ends_with("dort\n"));
        assert_eq!(
            BOOK[chapters[2].full.clone()].trim(),
            "## Eins\nText eins\n\n### Summary\nDas erste Fazit steht hier"
        );
        assert_eq!(BOOK[chapters[2].own.clone()].trim(), "## Eins\nText eins");
    }

    #[test]
    fn snippet_decides_between_equal_headings() {
        let chapters = chapters(BOOK);
        let found = find(
            &chapters,
            BOOK,
            Some("summary"),
            "Das zweite Fazit steht dort...",
        );
        assert_eq!(found, chapters.last());
        let found = find(&chapters, BOOK, Some("Summary"), "");
        assert_eq!(found, Some(&chapters[3]));
    }

    #[test]
    fn snippet_finds_the_chapter_without_a_heading() {
        let chapters = chapters(BOOK);
        let found = find(&chapters, BOOK, None, "...<b>zweite</b> Fazit steht dort");
        assert_eq!(found, chapters.last());
        let found = find(&chapters, BOOK, Some("unbekannt"), "Vorwort zum Buch");
        assert_eq!(found, chapters.first());
        assert_eq!(find(&chapters, BOOK, None, "ganz etwas anderes"), None);
        assert_eq!(find(&chapters, BOOK, None, ""), None);
    }

    #[test]
    fn search_terms_outweigh_the_rest_of_the_snippet() {
        let text =
            "# A\nviele Wörter ohne den Begriff stehen hier am Anfang\n# B\nhier Kafka kurz\n";
        let chapters = chapters(text);
        let snippet =
            "viele Wörter ohne den Begriff stehen hier am Anfang # B hier <b>Kafka</b> kurz";
        assert_eq!(find(&chapters, text, None, snippet), chapters.last());
    }

    #[test]
    fn indented_code_does_not_end_a_chapter() {
        let text =
            "# Buch\n\n    # Kommentar\n\t# noch einer\n    ```\n\nFortsetzung\n   ## Eins\n";
        let chapters = chapters(text);
        let headings: Vec<_> = chapters.iter().map(heading).collect();
        assert_eq!(headings, [Some("Buch"), Some("Eins")]);
        assert!(text[chapters[0].own.clone()].contains("Fortsetzung"));
    }

    #[test]
    fn longer_fence_contains_shorter_ones() {
        let text = "# A\n````md\n```\n# B\n```\n````\n# C\n```x``` inline\n# D\n";
        let headings: Vec<_> = chapters(text).into_iter().map(|c| c.heading).collect();
        assert_eq!(
            headings,
            [
                Some("A".to_owned()),
                Some("C".to_owned()),
                Some("D".to_owned())
            ]
        );
    }

    #[test]
    fn headings_need_a_space() {
        assert_eq!(parse_heading("## Titel ##"), Some((2, "Titel")));
        assert_eq!(parse_heading("## C#"), Some((2, "C#")));
        assert_eq!(parse_heading("## ##"), Some((2, "")));
        assert_eq!(parse_heading("#tag"), None);
        assert_eq!(parse_heading("####### zu tief"), None);
    }
}
