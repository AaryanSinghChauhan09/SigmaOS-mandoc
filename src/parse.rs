//! Parser: roff lines -> Document AST.

use crate::ast::{Block, Document};
use crate::expand::{expand, Strings};
use crate::lex::{lex, Line};

/// Parse roff source into a Document.
pub fn parse(input: &str) -> Document {
    Parser::new().parse(input)
}

struct Parser {
    strings: Strings,
    blocks: Vec<Block>,
    /// Accumulated paragraph runs (raw text, expanded at flush).
    para: Vec<String>,
    /// Pending tag for .TP/.IP/.It (raw text lines).
    tag: Option<Vec<String>>,
    /// Body lines of current tagged item.
    tag_body: Vec<String>,
    /// In literal mode (.nf/.Bd -literal).
    literal: bool,
    literal_lines: Vec<String>,
    /// In .Bd unfilled literal list? treat as literal until .Ed.
    bd_literal: bool,
    /// Indent stack for RS/RE and .in.
    indent: i32,
    /// .Bd arguments.
    bd_args: Vec<String>,
    /// .Bl list type.
    bl_type: Option<String>,
    /// Pending .It tag consumed flag.
    it_pending: bool,
}

impl Parser {
    fn new() -> Self {
        Self {
            strings: Strings::new(),
            blocks: Vec::new(),
            para: Vec::new(),
            tag: None,
            tag_body: Vec::new(),
            literal: false,
            literal_lines: Vec::new(),
            bd_literal: false,
            indent: 0,
            bd_args: Vec::new(),
            bl_type: None,
            it_pending: false,
        }
    }

    fn parse(mut self, input: &str) -> Document {
        let lines = lex(input);
        let mut i = 0;
        while i < lines.len() {
            match &lines[i] {
                Line::Request { name, args, .. } => {
                    let consumed = self.handle_request(name, args, &lines, i);
                    i += 1 + consumed;
                }
                Line::Text(t) => {
                    self.handle_text(t);
                    i += 1;
                }
            }
        }
        self.flush_para();
        self.flush_tag();
        if !self.literal_lines.is_empty() {
            self.blocks
                .push(Block::Literal(std::mem::take(&mut self.literal_lines)));
        }
        Document {
            blocks: std::mem::take(&mut self.blocks),
        }
    }

    /// Handle a request; return number of *additional* lines consumed.
    fn handle_request(&mut self, name: &str, args: &str, lines: &[Line], idx: usize) -> usize {
        match name {
            // ---- document header ----
            "TH" => {
                self.flush_para();
                let a: Vec<String> = args
                    .split_whitespace()
                    .map(|s| s.trim_matches('"').to_string())
                    .collect();
                self.blocks.push(Block::Header {
                    title: a.first().cloned().unwrap_or_default(),
                    section: a.get(1).cloned().unwrap_or_default(),
                    date: a.get(2).cloned().unwrap_or_default(),
                    source: a.get(3).cloned().unwrap_or_default(),
                    manual: a.get(4).cloned().unwrap_or_default(),
                });
            }
            "Dt" => {
                self.flush_para();
                let a: Vec<String> = args
                    .split_whitespace()
                    .map(|s| s.trim_matches('"').to_string())
                    .collect();
                self.blocks.push(Block::Header {
                    title: a.first().cloned().unwrap_or_default(),
                    section: String::new(),
                    date: a.get(1).cloned().unwrap_or_default(),
                    source: a.get(2).cloned().unwrap_or_default(),
                    manual: String::new(),
                });
            }
            // ---- sections ----
            "SH" | "Sh" => {
                self.flush_para();
                self.flush_tag();
                self.blocks.push(Block::Section(args.to_string()));
            }
            "SS" | "Ss" => {
                self.flush_para();
                self.blocks.push(Block::Subsection(args.to_string()));
            }
            // ---- paragraphs ----
            "PP" | "P" | "Pp" | "LP" | "HP" => {
                self.flush_para();
                if name == "Pp" || name == "PP" {
                    self.blocks.push(Block::Space(1));
                }
            }
            "PD" => {
                // paragraph distance — ignore (spacing is renderer's)
            }
            "br" => self.flush_para(),
            // ---- spacing ----
            "sp" => {
                self.flush_para();
                let n: usize = args.trim().parse().unwrap_or(1);
                self.blocks.push(Block::Space(n.max(1)));
            }
            // ---- font ----
            "B" | "BI" | "BR" => {
                self.para.push(font_wrap(args, "B"));
            }
            "I" | "IR" | "RI" => {
                self.para.push(font_wrap(args, "I"));
            }
            "R" => {
                self.para.push(font_wrap(args, "R"));
            }
            "ft" => {
                // ignore — font macros handle styling
            }
            // ---- tags / lists ----
            "TP" => {
                self.flush_para();
                self.flush_tag();
                if args.trim().is_empty() {
                    // Tag is the next input line — text or a font request (.B/.I...).
                    if let Some((t, used)) = self.next_tag(lines, idx + 1) {
                        self.tag = Some(vec![t]);
                        self.tag_body.clear();
                        return used;
                    }
                    self.tag = None;
                    self.tag_body.clear();
                } else {
                    self.tag = Some(vec![args.to_string()]);
                    self.tag_body.clear();
                }
            }
            "IP" => {
                self.flush_para();
                self.flush_tag();
                let a: Vec<&str> = args.split_whitespace().collect();
                // .IP [tag [indent]] — tag may be quoted/multiword
                let tag_text = if a.is_empty() {
                    String::new()
                } else {
                    // join all but last if last looks like indent number
                    if a.len() > 1 && a.last().unwrap().parse::<i32>().is_ok() {
                        a[..a.len() - 1].join(" ")
                    } else {
                        a.join(" ")
                    }
                };
                self.tag = Some(vec![tag_text]);
                self.tag_body.clear();
            }
            "It" => {
                self.flush_para();
                self.flush_tag();
                // All args on the .It line form the tag.
                self.tag = Some(vec![args.to_string()]);
                self.tag_body.clear();
                self.it_pending = true;
            }
            "Bl" => {
                self.flush_para();
                self.flush_tag();
                let a: Vec<&str> = args.split_whitespace().collect();
                self.bl_type = a.first().map(|s| s.to_string());
                if let Some(t) = &self.bl_type {
                    if t == "-literal" || t == "-unfilled" {
                        self.bd_literal = true;
                    }
                }
            }
            "El" => {
                self.flush_tag();
                self.bl_type = None;
                self.bd_literal = false;
            }
            "Bd" => {
                self.flush_para();
                self.bd_args = args.split_whitespace().map(|s| s.to_string()).collect();
                if self
                    .bd_args
                    .iter()
                    .any(|a| a == "-literal" || a == "-unfilled")
                {
                    self.bd_literal = true;
                } else {
                    self.literal = false;
                }
            }
            "Ed" => {
                if self.bd_literal {
                    self.bd_literal = false;
                    // literal_lines already collected via handle_text
                }
            }
            // ---- literal ----
            "nf" => {
                self.flush_para();
                self.literal = true;
            }
            "fi" => {
                self.literal = false;
                if !self.literal_lines.is_empty() {
                    self.blocks
                        .push(Block::Literal(std::mem::take(&mut self.literal_lines)));
                }
            }
            "EX" | "EE" => {
                if name == "EX" {
                    self.literal = true;
                } else {
                    self.literal = false;
                    if !self.literal_lines.is_empty() {
                        self.blocks
                            .push(Block::Literal(std::mem::take(&mut self.literal_lines)));
                    }
                }
            }
            // ---- indent ----
            "RS" => {
                self.flush_para();
                self.indent += 4;
                self.blocks.push(Block::Indent(self.indent));
            }
            "RE" => {
                self.flush_para();
                self.indent = (self.indent - 4).max(0);
                self.blocks.push(Block::Indent(self.indent));
            }
            "in" => {
                self.indent = args.trim().parse().unwrap_or(self.indent);
                self.blocks.push(Block::Indent(self.indent));
            }
            // ---- strings ----
            "ds" | "as" => {
                let mut it = args.splitn(2, char::is_whitespace);
                let key = it
                    .next()
                    .unwrap_or("")
                    .trim_matches(|c| c == '"' || c == '\'');
                let val = it.next().unwrap_or("").trim().trim_matches(|c| c == '"');
                if !key.is_empty() {
                    if name == "as" {
                        self.strings
                            .entry(key.to_string())
                            .or_default()
                            .push_str(val);
                    } else {
                        self.strings.insert(key.to_string(), val.to_string());
                    }
                }
            }
            // ---- conditionals (single-line) ----
            "ie" | "if" | "el" => {
                // We evaluate simple \n(.x conditions; everything else → false for .ie, true for .el.
                let cond_true = self.eval_cond(args);
                let execute = if name == "el" { !cond_true } else { cond_true };
                // The conditional's "then" text follows on same line after condition;
                // for our subset we only honor .ds-style assignments and font requests inline.
                if execute {
                    // Try to interpret remainder as a request or text.
                    if let Some((req, rargs)) = split_inline_request(args) {
                        self.handle_request(&req, &rargs, lines, idx);
                    }
                }
            }
            // ---- ignores ----
            "so" | "mso" | "de" | "am" | "ig" | "ec" | "rm" | "rn" | "ps" | "vs" | "ll" | "pl"
            | "po" | "ta" | "tc" | "na" | "ad" | "hy" | "nh" | "ce" | "ul" | "cu" | "ev" | "nr"
            | "rr" | "af" | "lf" | "hw" | "wh" | "ch" | "dt" | "MC" | "ns" | "pn" | "os" | "ls"
            | "mc" | "mk" | "rt" | "bp" | "ne" | "sv" | "ex" | "Tr" | "T{" | "T}" | "TS" | "TE" => {
            }
            _ => {
                // Unknown request: if it looks like text continuation, ignore.
            }
        }
        0
    }

    fn eval_cond(&self, args: &str) -> bool {
        // .ie \n(.g / .if \n(.T etc. Evaluate register conditions.
        let a = args.trim();
        let mut invert = false;
        let mut rest = a;
        if let Some(r) = rest.strip_prefix('!') {
            invert = true;
            rest = r.trim();
        }
        let val = if let Some(reg) = rest.strip_prefix("\\n(") {
            let name = reg
                .trim_end_matches(')')
                .trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.');
            match name {
                ".g" => false, // groff-only
                ".T" => true,  // troff-family output
                ".V" => true,  // groff version > 0
                ".A" => true,  // ascii output
                ".c" => false, // nroff
                ".R" => false, // ratio register
                ".S" => false, // space size register
                ".v" => false, // vertical spacing
                ".P" => false, // page length
                ".C" => false, // crop marks
                "h" => true,   // horizontal motion available
                "u" => true,   // horizontal motion available
                "p" => true,   // page motion available
                "v" => true,   // vertical motion available
                "z" => false,  // zero-width mode
                _ => false,
            }
        } else if rest.starts_with('\\') {
            false
        } else {
            // numeric/string comparison — treat non-empty as true only for "1"/"t"
            matches!(rest, "1" | "t" | "T" | "true")
        };
        val != invert
    }

    /// Take the next input line as a .TP tag: text line, or a font request
    /// (.B/.I/.BI/...) whose args form the tag. Returns (tag_text, lines_used).
    fn next_tag(&self, lines: &[Line], idx: usize) -> Option<(String, usize)> {
        if idx >= lines.len() {
            return None;
        }
        match &lines[idx] {
            Line::Text(t) if !t.trim().is_empty() => Some((t.clone(), 1)),
            Line::Request { name, args, .. }
                if matches!(
                    name.as_str(),
                    "B" | "I" | "BI" | "BR" | "IR" | "RI" | "IB" | "RB" | "R" | "ft"
                ) =>
            {
                let font = match name.as_str() {
                    "I" | "IR" | "RI" | "IB" => "I",
                    "R" | "ft" => "R",
                    _ => "B",
                };
                Some((font_wrap(args, font), 1))
            }
            _ => None,
        }
    }

    fn handle_text(&mut self, t: &str) {
        if self.literal || self.bd_literal {
            self.literal_lines.push(t.to_string());
            return;
        }
        // If a tag is pending body collection, route text there.
        if self.tag.is_some() {
            self.tag_body.push(t.to_string());
            return;
        }
        // Empty text line = paragraph break.
        if t.trim().is_empty() {
            self.flush_para();
            return;
        }
        self.para.push(t.to_string());
    }

    fn flush_para(&mut self) {
        if self.para.is_empty() {
            return;
        }
        let text = self.para.join(" ");
        self.para.clear();
        let runs = expand(&text, &self.strings);
        if !runs.is_empty() {
            self.blocks.push(Block::Para(runs));
        }
    }

    fn flush_tag(&mut self) {
        self.flush_para();
        if self.tag.is_some() || !self.tag_body.is_empty() {
            let tag_runs = self
                .tag
                .take()
                .map(|v| expand(&v.join(" "), &self.strings))
                .unwrap_or_default();
            let body_text = self.tag_body.join(" ");
            self.tag_body.clear();
            self.it_pending = false;
            let body = expand(&body_text, &self.strings);
            if !tag_runs.is_empty() || !body.is_empty() {
                self.blocks.push(Block::Tagged {
                    tag: tag_runs,
                    body,
                });
            }
        }
    }
}

/// Wrap args in font markers for .B/.I macros.
fn font_wrap(args: &str, font: &str) -> String {
    if args.trim().is_empty() {
        return String::new();
    }
    // Alternate font per word for mixed macros (BI, BR...): first word font1, rest font2.
    let f1 = match font {
        "B" => '\\',
        _ => '\\',
    };
    let _ = f1;
    // Simple approach: wrap whole arg string with \f escapes.
    let (open, close) = match font {
        "B" => ("\\fB", "\\fP"),
        "I" => ("\\fI", "\\fP"),
        "R" => ("\\fR", "\\fP"),
        _ => ("", ""),
    };
    format!("{}{}{}", open, args, close)
}

/// If args begins with an inline request like `.ds X Y` (after .ie), split it.
fn split_inline_request(args: &str) -> Option<(String, String)> {
    let t = args.trim_start();
    if t.starts_with('.') || t.starts_with('\'') {
        let t = t[1..].trim_start();
        let (name, rest) = match t.find(char::is_whitespace) {
            Some(i) => (&t[..i], t[i..].trim()),
            None => (t, ""),
        };
        if !name.is_empty() {
            return Some((name.to_string(), rest.to_string()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Block;

    #[test]
    fn parses_th_and_sh() {
        // Arrange
        let src = ".TH LS 1\"\"\"\" \"GNU\"\n.SH NAME\nls \\- list\n";
        // Act
        let doc = parse(src);
        // Assert
        assert!(matches!(&doc.blocks[0], Block::Header { title, .. } if title == "LS"));
        assert!(matches!(&doc.blocks[1], Block::Section(s) if s == "NAME"));
    }

    #[test]
    fn paragraph_collects_text() {
        // Arrange
        let src = ".PP\nfirst line\nsecond line\n";
        // Act
        let doc = parse(src);
        // Assert — one Para with joined text
        let paras: Vec<_> = doc
            .blocks
            .iter()
            .filter(|b| matches!(b, Block::Para(_)))
            .collect();
        assert_eq!(paras.len(), 1);
    }

    #[test]
    fn tp_tagged_paragraph() {
        // Arrange
        let src = ".TP\n\\-f\nUse this flag.\n";
        // Act
        let doc = parse(src);
        // Assert
        let tagged: Vec<_> = doc
            .blocks
            .iter()
            .filter(|b| matches!(b, Block::Tagged { .. }))
            .collect();
        assert_eq!(tagged.len(), 1);
    }

    #[test]
    fn nf_literal_block() {
        // Arrange
        let src = ".nf\nline1\nline2\n.fi\n";
        // Act
        let doc = parse(src);
        // Assert
        assert!(doc
            .blocks
            .iter()
            .any(|b| matches!(b, Block::Literal(l) if l.len() == 2)));
    }

    #[test]
    fn ds_string_then_reference() {
        // Arrange
        let src = ".ds Aq \'\ntext \\*(Aq here\n";
        // Act
        let doc = parse(src);
        // Assert — the apostrophe should appear in a Para
        let has_apostrophe = doc.blocks.iter().any(|b| {
            if let Block::Para(runs) = b {
                runs.iter().any(|r| r.text.contains('\''))
            } else {
                false
            }
        });
        assert!(has_apostrophe);
    }

    #[test]
    fn mdoc_sh_parses() {
        // Arrange
        let src = ".Dd March 2020\n.Dt LS 1\n.Sh NAME\n.Nm ls\nNd list files\n";
        // Act
        let doc = parse(src);
        // Assert
        assert!(doc
            .blocks
            .iter()
            .any(|b| matches!(b, Block::Section(s) if s == "NAME")));
        assert!(doc.blocks.iter().any(|b| matches!(b, Block::Header { .. })));
    }
}
