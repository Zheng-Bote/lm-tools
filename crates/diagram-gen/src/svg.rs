//! Farben, Schriften und gemeinsame Bausteine der SVGs.

pub const PAPER: &str = "#f5f5f5";
pub const INK: &str = "#2d3142";
pub const MUTED: &str = "#4f5d75";
pub const SOFT: &str = "#5a6580";
pub const RULE: &str = "rgba(45,49,66,0.14)";
pub const RULE_SOLID: &str = "#bfc0c0";
pub const ZONE_FILL: &str = "rgba(45,49,66,0.025)";
pub const ACCENT: &str = "#bf4520";
pub const ACCENT_TINT: &str = "rgba(191,69,32,0.12)";
pub const MUTED_TINT: &str = "rgba(79,93,117,0.15)";

pub const SANS: &str = "'Geist', system-ui, -apple-system, 'Segoe UI', sans-serif";
pub const MONO: &str = "'Geist Mono', ui-monospace, 'SFMono-Regular', Menlo, monospace";

/// Geschätzte Breite eines Zeichens je Pixel Schriftgröße.
pub const SANS_WIDTH: f64 = 0.60;
pub const MONO_WIDTH: f64 = 0.62;

pub const LEFT_MARGIN: i64 = 24;
const HEADER_Y: i64 = 24;

/// Escapt Text für Inhalt und Attribute.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// Zeichen, die XML 1.0 erlaubt. Andere lassen sich auch nicht escapen.
pub fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..)
}

/// Rundet auf das 4px-Raster auf.
pub fn round4(value: f64) -> i64 {
    (value / 4.0).ceil() as i64 * 4
}

/// Breite nach Anzahl der Unicode-Zeichen, nicht der Bytes.
pub fn text_width(text: &str, font_size: f64, char_width: f64) -> f64 {
    text.chars().count() as f64 * font_size * char_width
}

/// Kürzt Text mit „…“, sodass er in `max_px` passt.
pub fn truncate(text: &str, max_px: f64, font_size: f64, char_width: f64) -> String {
    if text_width(text, font_size, char_width) <= max_px {
        return text.to_owned();
    }
    let max_chars = ((max_px / (font_size * char_width)) as usize)
        .saturating_sub(1)
        .max(4);
    let cut: String = text.chars().take(max_chars).collect();
    let cut = cut.trim_end_matches([' ', ',', ';', ':', '-']);
    format!("{cut}…")
}

/// Beginn der Datei bis einschließlich Titelzeilen.
pub struct Head<'a> {
    pub prefix: &'a str,
    pub eyebrow: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub desc: &'a str,
    pub width: i64,
    pub height: i64,
}

impl Head<'_> {
    pub fn lines(&self) -> Vec<String> {
        let Self {
            prefix,
            eyebrow,
            width,
            height,
            ..
        } = self;
        let title = esc(self.title);
        let desc = esc(self.desc);
        let mut out = vec![
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-labelledby="{prefix}-title {prefix}-desc">"#
            ),
            format!(r#"  <title id="{prefix}-title">{title}</title>"#),
            format!(r#"  <desc id="{prefix}-desc">{desc}</desc>"#),
            "  <defs>".to_owned(),
            marker("arrow", MUTED),
            marker("arrow-accent", ACCENT),
            "  </defs>".to_owned(),
            format!(r#"  <rect x="0" y="0" width="{width}" height="{height}" fill="{PAPER}"/>"#),
            format!(
                r#"  <text x="{LEFT_MARGIN}" y="{HEADER_Y}" font-family="{MONO}" font-size="8" letter-spacing="0.16em" fill="{SOFT}">{eyebrow}</text>"#
            ),
            format!(
                r#"  <text x="{LEFT_MARGIN}" y="{}" font-family="{SANS}" font-size="18" font-weight="700" fill="{INK}">{title}</text>"#,
                HEADER_Y + 20
            ),
        ];
        if !self.subtitle.is_empty() {
            out.push(format!(
                r#"  <text x="{LEFT_MARGIN}" y="{}" font-family="{SANS}" font-size="11" fill="{MUTED}">{}</text>"#,
                HEADER_Y + 36,
                esc(self.subtitle)
            ));
        }
        out
    }
}

/// Oberkante des Inhalts unter den Titelzeilen.
pub fn content_top(subtitle: &str) -> i64 {
    HEADER_Y + if subtitle.is_empty() { 32 } else { 48 }
}

fn marker(id: &str, fill: &str) -> String {
    format!(
        r#"    <marker id="{id}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 1.5 L 8.5 5 L 0 8.5 z" fill="{fill}"/></marker>"#
    )
}

/// Beschriftung eines Legendeneintrags.
pub fn legend_text(x: f64, legend_y: i64, label: &str) -> String {
    format!(
        r#"  <text x="{x:.1}" y="{}" font-family="{MONO}" font-size="8" fill="{SOFT}">{label}</text>"#,
        legend_y + 4
    )
}

pub fn finish(mut out: Vec<String>) -> String {
    out.push("</svg>\n".to_owned());
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn misst_und_kuerzt_nach_zeichen() {
        assert_eq!(text_width("äöü", 10.0, 0.5), 15.0);
        assert_eq!(truncate("Prüfung", 100.0, 11.0, SANS_WIDTH), "Prüfung");
        assert_eq!(truncate("Über, und mehr", 40.0, 11.0, SANS_WIDTH), "Über…");
        assert_eq!(truncate("abcdefgh", 1.0, 11.0, SANS_WIDTH), "abcd…");
    }

    #[test]
    fn rundet_haelften_wie_python_zur_geraden_ziffer() {
        let rounded: Vec<_> = [0.25, 0.75, 1.25, 100.35, 2.45]
            .iter()
            .map(|value| format!("{value:.1}"))
            .collect();
        assert_eq!(rounded, ["0.2", "0.8", "1.2", "100.3", "2.5"]);
    }
}
