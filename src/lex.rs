//! Input lexer — splits roff source into request lines and text lines,
//! joining `\`-continued lines.

/// A logical input line.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// A request: `.name args...` or `'name args...` (no-break control).
    Request {
        /// Request name (without leading . or ').
        name: String,
        /// Raw argument string.
        args: String,
        /// Whether the control char was `'` (no-break).
        nobreak: bool,
    },
    /// A text line (may contain escapes).
    Text(String),
}

/// Lex roff source into logical lines.
pub fn lex(input: &str) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let mut pending: Option<String> = None;
    for raw in input.lines() {
        // join continuation: previous line ended with unescaped backslash
        let mut line = match pending.take() {
            Some(p) => {
                let mut s = p;
                s.push_str(raw);
                s
            }
            None => raw.to_string(),
        };
        // strip trailing comment? "\" comments are handled in parser for
        // requests; in text lines '"' starts comment only in requests.
        // continuation check: ends with odd number of backslashes
        let bs = line.chars().rev().take_while(|&c| c == '\\').count();
        if bs % 2 == 1 {
            line.pop(); // drop the continuation backslash
            pending = Some(line);
            continue;
        }
        out.push(classify(&line));
    }
    if let Some(p) = pending {
        out.push(classify(&p));
    }
    out
}

fn classify(line: &str) -> Line {
    let t = line.trim_end();
    if t.is_empty() {
        return Line::Text(String::new());
    }
    let bytes = t.as_bytes();
    if bytes[0] == b'.' || bytes[0] == b'\'' {
        let nobreak = bytes[0] == b'\'';
        let rest = t[1..].trim_start();
        // split name from args at first whitespace
        let (name, args) = match rest.find(char::is_whitespace) {
            Some(i) => (&rest[..i], rest[i..].trim()),
            None => (rest, ""),
        };
        Line::Request {
            name: name.to_string(),
            args: args.to_string(),
            nobreak,
        }
    } else {
        Line::Text(t.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_requests_and_text() {
        // Arrange + Act
        let lines = lex(".TH LS 1\nls \\- list\n.SH NAME\nplain text\n");
        // Assert
        assert!(matches!(&lines[0], Line::Request { name, .. } if name == "TH"));
        assert!(matches!(&lines[1], Line::Text(t) if t.contains("list")));
        assert!(matches!(&lines[2], Line::Request { name, .. } if name == "SH"));
    }

    #[test]
    fn joins_backslash_continuation() {
        // Arrange + Act
        let lines = lex(".B one \\\n two\nnext\n");
        // Assert — the .B request args should contain "one  two"
        match &lines[0] {
            Line::Request { args, .. } => assert!(args.contains("one") && args.contains("two")),
            _ => panic!("expected request"),
        }
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn empty_lines_are_text() {
        // Arrange + Act
        let lines = lex("a\n\nb\n");
        // Assert
        assert_eq!(lines.len(), 3);
        assert!(matches!(&lines[1], Line::Text(t) if t.is_empty()));
    }
}
