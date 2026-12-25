//! Hauptinhalt einer Seite als Markdown.

use crate::{Loaded, WebError};
use dom_smoothie::Readability;
use htmd::element_handler::{Element, Handlers};
use htmd::{HtmlToMarkdown, HtmlToMarkdownBuilder};

pub struct Document {
    pub url: String,
    pub title: String,
    pub markdown: String,
    /// Wie `markdown`, aber ohne Bilder und Linkziele. Die kosten das Modell nur Platz.
    pub plain: String,
    /// Kein Artikel erkannt, deshalb die ganze Seite samt Menüs.
    pub whole_page: bool,
}

pub fn extract(loaded: Loaded) -> Result<Document, WebError> {
    let Loaded { url, body, is_html } = loaded;
    let document = if is_html {
        let article = Readability::new(body.as_str(), Some(&url), None)
            .and_then(|mut readability| readability.parse())
            .ok()
            .filter(|article| !article.text_content.trim().is_empty());
        match article {
            Some(article) => Document {
                url,
                title: article.title.trim().to_owned(),
                markdown: to_markdown(&article.content)?,
                plain: to_plain(&article.content)?,
                whole_page: false,
            },
            None => Document {
                url,
                title: String::new(),
                markdown: to_markdown(&body)?,
                plain: to_plain(&body)?,
                whole_page: true,
            },
        }
    } else {
        Document {
            url,
            title: String::new(),
            markdown: body.trim().to_owned(),
            plain: body.trim().to_owned(),
            whole_page: false,
        }
    };
    if document.markdown.is_empty() {
        return Err(WebError::Empty);
    }
    Ok(document)
}

fn builder() -> HtmlToMarkdownBuilder {
    HtmlToMarkdown::builder().skip_tags(vec![
        "script", "style", "noscript", "template", "svg", "iframe", "head",
    ])
}

fn to_markdown(html: &str) -> Result<String, WebError> {
    convert(&builder().build(), html)
}

fn to_plain(html: &str) -> Result<String, WebError> {
    let converter = builder()
        .add_handler(vec!["img"], |_: &dyn Handlers, _: &Element| None)
        .add_handler(vec!["a"], |handlers: &dyn Handlers, link: &Element| {
            Some(handlers.walk_children(link.node, link.context))
        })
        .build();
    convert(&converter, html)
}

fn convert(converter: &HtmlToMarkdown, html: &str) -> Result<String, WebError> {
    let markdown = converter
        .convert(html)
        .map_err(|e| WebError::Load(e.to_string()))?;
    Ok(markdown.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(body: String) -> Loaded {
        Loaded {
            url: "https://example.com/a/b".to_owned(),
            body,
            is_html: true,
        }
    }

    #[test]
    fn keeps_the_article_and_drops_the_rest() {
        let paragraph =
            "Der Zug fährt heute nicht, weil die Strecke gesperrt ist, und zwar bis März. ";
        let page = format!(
            "<html><head><title>Sperrung</title><script>var x = 'geheim';</script></head><body>
             <nav><a href='/start'>Startseite</a></nav>
             <article><h2>Details</h2><p>{0}</p><p>{0}</p><p>{0}<a href='/plan'>Fahrplan</a></p></article>
             <footer>Impressum</footer></body></html>",
            paragraph.repeat(4)
        );
        let document = extract(html(page)).unwrap();
        assert_eq!(document.title, "Sperrung");
        assert!(!document.whole_page);
        assert!(
            document.markdown.contains("## Details"),
            "{}",
            document.markdown
        );
        assert!(
            document.markdown.contains("(https://example.com/plan)"),
            "{}",
            document.markdown
        );
        assert!(document.plain.contains("Fahrplan"));
        assert!(
            !document.plain.contains("example.com"),
            "{}",
            document.plain
        );
        for unwanted in ["geheim", "Startseite", "Impressum"] {
            assert!(!document.markdown.contains(unwanted), "{unwanted}");
        }
    }

    #[test]
    fn empty_pages_are_an_error() {
        let page = "<html><body><div id='app'></div><script>start()</script></body></html>";
        assert!(matches!(
            extract(html(page.to_owned())),
            Err(WebError::Empty)
        ));
    }

    #[test]
    fn plain_text_stays_unchanged() {
        let loaded = Loaded {
            url: String::new(),
            body: "# Titel\n\n<b>roh</b>\n".to_owned(),
            is_html: false,
        };
        assert_eq!(extract(loaded).unwrap().markdown, "# Titel\n\n<b>roh</b>");
    }
}
