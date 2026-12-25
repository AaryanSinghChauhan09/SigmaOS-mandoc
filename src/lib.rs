//! SigmaOS-mandoc — roff/man/mdoc man-page renderer.
//!
//! Parses man(7) and mdoc(7) macro packages plus the common groff escape
//! subset into a Document AST, then renders to plain text (nroff-style) or
//! HTML. Inspired by the classic Unix man-page toolchain.

#![forbid(unsafe_code)]

pub mod ast;
pub mod expand;
pub mod lex;
pub mod parse;
pub mod render;

use std::fs;
use std::io::Read;
use std::path::Path;

use thiserror::Error;

/// Output backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderBackend {
    /// Plain text, filled to width.
    #[default]
    Text,
    /// HTML document.
    Html,
}

/// Render options.
#[derive(Debug, Clone)]
pub struct RenderOpts {
    /// Output backend.
    pub backend: RenderBackend,
    /// Line width for text output.
    pub width: usize,
    /// Base indentation (text backend).
    pub indent: i32,
    /// Document title (used in HTML <title>).
    pub title: String,
}

impl Default for RenderOpts {
    fn default() -> Self {
        Self {
            backend: RenderBackend::Text,
            width: 78,
            indent: 0,
            title: String::new(),
        }
    }
}

/// Errors from mandoc rendering.
#[derive(Debug, Error)]
pub enum MandocError {
    /// I/O failure reading input.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// Input is not valid UTF-8 (and not gzipped UTF-8).
    #[error("input is not valid UTF-8")]
    Encoding,
    /// Decompression failure.
    #[error("decompression error: {0}")]
    Decompress(String),
}

/// Render roff source text.
pub fn render(input: &str, opts: &RenderOpts) -> String {
    let doc = parse::parse(input);
    match opts.backend {
        RenderBackend::Text => render::text::render(&doc, opts.width, opts.indent),
        RenderBackend::Html => {
            let title = if opts.title.is_empty() {
                doc_title(&doc)
            } else {
                opts.title.clone()
            };
            render::html::render(&doc, &title)
        }
    }
}

/// Read a man page file (plain or .gz) and render it.
pub fn render_file(path: &Path, opts: &RenderOpts) -> Result<String, MandocError> {
    let bytes = fs::read(path)?;
    let text = decode_input(&bytes)?;
    Ok(render(&text, opts))
}

/// Decode raw bytes: gzip magic → inflate, else UTF-8.
pub fn decode_input(bytes: &[u8]) -> Result<String, MandocError> {
    if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let mut out = String::new();
        flate2::read::GzDecoder::new(bytes)
            .read_to_string(&mut out)
            .map_err(|e| MandocError::Decompress(e.to_string()))?;
        return Ok(out);
    }
    String::from_utf8(bytes.to_vec()).map_err(|_| MandocError::Encoding)
}

fn doc_title(doc: &ast::Document) -> String {
    for b in &doc.blocks {
        if let ast::Block::Header { title, section, .. } = b {
            return format!("{}({})", title, section);
        }
    }
    "man page".to_string()
}

/// List available section names in document order (diagnostics).
pub fn sections(input: &str) -> Vec<String> {
    let doc = parse::parse(input);
    doc.blocks
        .iter()
        .filter_map(|b| match b {
            ast::Block::Section(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_simple_man_page() {
        // Arrange
        let src = ".TH FOO 1\"\"\"\" \"SigmaOS\"\n.SH NAME\nfoo \\- does things\n.SH SYNOPSIS\n.B foo\n[options]\n";
        // Act
        let out = render(src, &RenderOpts::default());
        // Assert
        assert!(out.contains("FOO(1)"));
        assert!(out.contains("NAME"));
        assert!(out.contains("does things"));
    }

    #[test]
    fn html_backend_produces_document() {
        // Arrange
        let src = ".TH X 1\n.SH NAME\nx \\- x\n";
        let opts = RenderOpts {
            backend: RenderBackend::Html,
            ..Default::default()
        };
        // Act
        let out = render(src, &opts);
        // Assert
        assert!(out.contains("<!DOCTYPE html>"));
        assert!(out.contains("<h2>NAME</h2>"));
    }

    #[test]
    fn gz_input_decodes() {
        // Arrange
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        use std::io::Write;
        enc.write_all(b".TH T 1\n.SH N\nx\n").unwrap();
        let gz = enc.finish().unwrap();
        // Act
        let text = decode_input(&gz).unwrap();
        // Assert
        assert!(text.contains(".TH"));
    }

    #[test]
    fn invalid_utf8_errors() {
        // Arrange + Act + Assert
        assert!(matches!(
            decode_input(&[0xff, 0xfe, 0x00]),
            Err(MandocError::Encoding)
        ));
    }

    #[test]
    fn sections_lists_headers() {
        // Arrange
        let src = ".SH A\nx\n.SH B\ny\n";
        // Act
        let s = sections(src);
        // Assert
        assert_eq!(s, vec!["A".to_string(), "B".to_string()]);
    }
}
