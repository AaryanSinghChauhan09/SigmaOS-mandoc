//! Plain-text renderer (nroff-style).

use crate::ast::{Block, Document};
use crate::expand::{Font, Run};

/// Render a Document to plain text at the given width and base indent.
pub fn render(doc: &Document, width: usize, base_indent: i32) -> String {
    let mut out = String::new();
    let mut indent = base_indent.max(0) as usize;
    let mut first_block = true;

    for block in &doc.blocks {
        match block {
            Block::Header { .. } => {
                // Header is metadata; emit a compact title line.
                if let Block::Header { title, section, .. } = block {
                    let line = format!("{}({})", title, section);
                    out.push_str(&line);
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Section(name) => {
                out.push('\n');
                out.push_str(&runs_plain(&expand_section(name)));
                out.push_str("\n\n");
            }
            Block::Subsection(name) => {
                out.push_str(&runs_plain(&expand_section(name)));
                out.push_str("\n\n");
            }
            Block::Para(runs) => {
                let text = runs_to_string(runs);
                if !text.trim().is_empty() {
                    out.push_str(&fill(&text, width, indent));
                    out.push('\n');
                }
            }
            Block::Tagged { tag, body } => {
                let tag_text = runs_to_string(tag);
                let body_text = runs_to_string(body);
                let body_indent = indent + 4;
                out.push_str(&" ".repeat(indent));
                out.push_str(&tag_text);
                out.push('\n');
                if !body_text.trim().is_empty() {
                    out.push_str(&fill_hanging(&body_text, width, body_indent));
                    out.push('\n');
                }
            }
            Block::Literal(lines) => {
                out.push('\n');
                for l in lines {
                    out.push_str(&" ".repeat(indent));
                    out.push_str(l);
                    out.push('\n');
                }
            }
            Block::Space(n) => {
                for _ in 0..*n {
                    out.push('\n');
                }
            }
            Block::Break => {
                out.push('\n');
            }
            Block::Indent(n) => {
                indent = (*n).max(0) as usize;
            }
            Block::Ignore => {}
        }
        let _ = first_block;
        first_block = false;
    }
    // collapse >2 consecutive blank lines
    collapse_blank(&out)
}

fn collapse_blank(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut blanks = 0;
    for line in s.lines() {
        if line.trim().is_empty() {
            blanks += 1;
            if blanks <= 2 {
                out.push('\n');
            }
        } else {
            blanks = 0;
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Greedy word fill to width with hanging indent.
fn fill(text: &str, width: usize, indent: usize) -> String {
    fill_hanging(text, width, indent)
}

fn fill_hanging(text: &str, width: usize, indent: usize) -> String {
    let avail = width.saturating_sub(indent).max(10);
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut lines = Vec::new();
    let mut cur = String::new();
    for w in words {
        if cur.is_empty() {
            cur.push_str(w);
        } else if cur.len() + 1 + w.len() <= avail {
            cur.push(' ');
            cur.push_str(w);
        } else {
            lines.push(std::mem::take(&mut cur));
            cur.push_str(w);
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    let pad = " ".repeat(indent);
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i == 0 {
            out.push_str(l);
        } else {
            out.push_str(&pad);
            out.push_str(l);
        }
        out.push('\n');
    }
    out.trim_end_matches('\n').to_string()
}

fn expand_section(name: &str) -> Vec<Run> {
    vec![Run {
        text: name.to_string(),
        font: Font::B,
    }]
}

fn runs_plain(runs: &[Run]) -> String {
    runs_to_string(runs)
}

pub(crate) fn runs_to_string(runs: &[Run]) -> String {
    runs.iter().map(|r| r.text.as_str()).collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Block, Document};
    use crate::expand::Font;

    fn doc(blocks: Vec<Block>) -> Document {
        Document { blocks }
    }

    #[test]
    fn fills_paragraph_to_width() {
        // Arrange
        let runs = vec![Run {
            text: "word ".repeat(30).trim().to_string(),
            font: Font::R,
        }];
        let d = doc(vec![Block::Para(runs)]);
        // Act
        let out = render(&d, 40, 0);
        // Assert — multiple lines, none over width
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|l| l.len() <= 40));
    }

    #[test]
    fn section_header_emitted() {
        // Arrange
        let d = doc(vec![Block::Section("NAME".into())]);
        // Act
        let out = render(&d, 72, 0);
        // Assert
        assert!(out.contains("NAME"));
    }

    #[test]
    fn tagged_item_hangs() {
        // Arrange
        let d = doc(vec![Block::Tagged {
            tag: vec![Run {
                text: "-f".into(),
                font: Font::B,
            }],
            body: vec![Run {
                text: "a fairly long body that should wrap onto continuation lines".into(),
                font: Font::R,
            }],
        }]);
        // Act
        let out = render(&d, 40, 0);
        // Assert
        assert!(out.contains("-f"));
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines.len() >= 2);
    }

    #[test]
    fn literal_block_preserved() {
        // Arrange
        let d = doc(vec![Block::Literal(vec![
            "line1".into(),
            "  indented".into(),
        ])]);
        // Act
        let out = render(&d, 72, 0);
        // Assert
        assert!(out.contains("line1"));
        assert!(out.contains("  indented"));
    }
}
