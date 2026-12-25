//! Document AST for rendered man pages.

use crate::expand::Run;

/// Document block.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// .TH header: title, section, date, source, manual.
    Header {
        /// title.
        title: String,
        /// section number/name.
        section: String,
        /// date.
        date: String,
        /// source.
        source: String,
        /// manual volume.
        manual: String,
    },
    /// .Sh/.SH section heading.
    Section(String),
    /// .Ss subsection heading.
    Subsection(String),
    /// Normal paragraph (filled).
    Para(Vec<Run>),
    /// Hanging-indent tagged paragraph (.TP/.IP/.It): tag + body.
    Tagged {
        /// Tag runs.
        tag: Vec<Run>,
        /// Body paragraph.
        body: Vec<Run>,
    },
    /// Literal/example block (.nf/.EX): raw text lines.
    Literal(Vec<String>),
    /// Vertical space (n blank lines).
    Space(usize),
    /// Line break within paragraph.
    Break,
    /// Indent change marker (renderers track indent).
    Indent(i32),
    /// Ignored content (comments, unknowns, .TS tables raw).
    Ignore,
}

/// A parsed document.
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// Ordered blocks.
    pub blocks: Vec<Block>,
}
