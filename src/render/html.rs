//! HTML renderer — semantic man-page markup.

use crate::ast::{Block, Document};
use crate::expand::{Font, Run};
use crate::render::text::runs_to_string;

/// Render a Document to an HTML fragment.
pub fn render(doc: &Document, title: &str) -> String {
    let mut out = String::new();
    out.push_str("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\">\n");
    out.push_str(&format!("<title>{}</title>\n", html_escape(title)));
    out.push_str(
        "<style>body{font-family:serif;max-width:46em;margin:2em auto;padding:0 1em}\
                  h1{font-size:1.4em;border-bottom:1px solid #ccc;padding-bottom:.2em}\
                  h2{font-size:1.1em;margin-top:1.5em}\
                  h3{font-size:1em;margin-top:1em}\
                  dl{margin:.5em 0}\
                  dt{font-weight:bold;float:left;clear:left;margin-right:1em}\
                  dd{margin-left:4em;margin-bottom:.4em}\
                  pre{background:#f4f4f4;padding:.5em;overflow-x:auto}\
                  code{font-family:monospace}\
                  .meta{color:#666;font-size:.9em}\
                  </style>\n</head><body>\n",
    );

    for block in &doc.blocks {
        match block {
            Block::Header {
                title: t,
                section,
                date,
                source,
                manual,
            } => {
                out.push_str(&format!(
                    "<h1>{}({})</h1>\n",
                    html_escape(t),
                    html_escape(section)
                ));
                let meta = [date, source, manual]
                    .iter()
                    .filter(|s| !s.is_empty())
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(" · ");
                if !meta.is_empty() {
                    out.push_str(&format!("<p class=\"meta\">{}</p>\n", html_escape(&meta)));
                }
            }
            Block::Section(name) => {
                out.push_str(&format!(
                    "<h2>{}</h2>\n",
                    html_escape(&runs_to_string(&section_runs(name)))
                ));
            }
            Block::Subsection(name) => {
                out.push_str(&format!(
                    "<h3>{}</h3>\n",
                    html_escape(&runs_to_string(&section_runs(name)))
                ));
            }
            Block::Para(runs) => {
                out.push_str("<p>");
                out.push_str(&runs_html(runs));
                out.push_str("</p>\n");
            }
            Block::Tagged { tag, body } => {
                out.push_str("<dl><dt>");
                out.push_str(&runs_html(tag));
                out.push_str("</dt><dd>");
                out.push_str(&runs_html(body));
                out.push_str("</dd></dl>\n");
            }
            Block::Literal(lines) => {
                out.push_str("<pre><code>");
                for l in lines {
                    out.push_str(&html_escape(l));
                    out.push('\n');
                }
                out.push_str("</code></pre>\n");
            }
            Block::Space(_) | Block::Break => {}
            Block::Indent(_) => {}
            Block::Ignore => {}
        }
    }
    out.push_str("</body></html>\n");
    out
}

fn section_runs(name: &str) -> Vec<Run> {
    vec![Run {
        text: name.to_string(),
        font: Font::R,
    }]
}

fn runs_html(runs: &[Run]) -> String {
    let mut out = String::new();
    for r in runs {
        let esc = html_escape(&r.text);
        match r.font {
            Font::B => out.push_str(&format!("<strong>{}</strong>", esc)),
            Font::I => out.push_str(&format!("<em>{}</em>", esc)),
            Font::R => out.push_str(&esc),
        }
    }
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Block, Document};
    use crate::expand::{Font, Run};

    #[test]
    fn header_becomes_h1() {
        // Arrange
        let d = Document {
            blocks: vec![Block::Header {
                title: "LS".into(),
                section: "1".into(),
                date: "2020".into(),
                source: "GNU".into(),
                manual: String::new(),
            }],
        };
        // Act
        let html = render(&d, "LS(1)");
        // Assert
        assert!(html.contains("<h1>LS(1)</h1>"));
        assert!(html.contains("GNU"));
    }

    #[test]
    fn runs_get_font_tags() {
        // Arrange
        let runs = vec![
            Run {
                text: "plain".into(),
                font: Font::R,
            },
            Run {
                text: "bold".into(),
                font: Font::B,
            },
            Run {
                text: "it".into(),
                font: Font::I,
            },
        ];
        // Act
        let html = runs_html(&runs);
        // Assert
        assert!(html.contains("plain<strong>bold</strong><em>it</em>"));
    }

    #[test]
    fn html_escapes_specials() {
        // Arrange + Act
        let esc = html_escape("<b>&\"x\"");
        // Assert
        assert_eq!(esc, "&lt;b&gt;&amp;&quot;x&quot;");
    }

    #[test]
    fn tagged_becomes_dl() {
        // Arrange
        let d = Document {
            blocks: vec![Block::Tagged {
                tag: vec![Run {
                    text: "-f".into(),
                    font: Font::B,
                }],
                body: vec![Run {
                    text: "flag body".into(),
                    font: Font::R,
                }],
            }],
        };
        // Act
        let html = render(&d, "x");
        // Assert
        assert!(html.contains("<dl><dt>"));
        assert!(html.contains("flag body"));
    }
}
