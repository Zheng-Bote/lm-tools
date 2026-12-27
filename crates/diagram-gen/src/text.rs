//! Textregeln, die der Python-Version entsprechen müssen, damit die SVGs gleich bleiben.

/// Python zählt anders als Rust auch U+001C bis U+001F zu den Leerzeichen.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Wie `str.strip()`.
pub fn strip(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// Wie `str.splitlines()`.
pub fn lines(text: &str) -> impl Iterator<Item = &str> {
    // `\r\n` liefert zwei Trenner und damit eine leere Zeile zu viel. Deshalb wird
    // `\r\n` als Ganzes behandelt.
    let mut rest = Some(text);
    std::iter::from_fn(move || {
        let current = rest.filter(|text| !text.is_empty())?;
        let Some((at, c)) = current.char_indices().find(|(_, c)| is_line_break(*c)) else {
            rest = None;
            return Some(current);
        };
        let next = &current[at + c.len_utf8()..];
        rest = Some(if c == '\r' {
            next.strip_prefix('\n').unwrap_or(next)
        } else {
            next
        });
        Some(&current[..at])
    })
}

fn is_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}'..='\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trennt_zeilen_wie_python() {
        let split: Vec<_> = lines("a\r\nb\rc\n\nd\u{2028}e\n").collect();
        assert_eq!(split, ["a", "b", "c", "", "d", "e"]);
        assert_eq!(lines("").count(), 0);
    }

    #[test]
    fn entfernt_leerzeichen_wie_python() {
        assert_eq!(strip("\u{1f}\u{a0} a b \t\u{85}"), "a b");
        assert_eq!(strip("\u{200b}a"), "\u{200b}a");
    }
}
