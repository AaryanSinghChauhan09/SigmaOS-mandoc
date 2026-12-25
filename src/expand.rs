//! Escape-sequence and string expansion producing styled runs.

/// Font state for a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Font {
    /// Roman (default).
    #[default]
    R,
    /// Bold.
    B,
    /// Italic.
    I,
}

/// A styled text run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// Text content.
    pub text: String,
    /// Font.
    pub font: Font,
}

impl Run {
    fn new(text: impl Into<String>, font: Font) -> Self {
        Self {
            text: text.into(),
            font,
        }
    }
}

/// String definitions from `.ds`/`.as` (name -> value, already expanded).
pub type Strings = std::collections::BTreeMap<String, String>;

/// Expand roff escapes in `input` into styled runs.
/// `strings` provides `.ds`-defined `\*(xx)` values.
pub fn expand(input: &str, strings: &Strings) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut font = Font::R;
    let mut prev = Font::R;
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut buf = String::new();
    let mut buf_font = font;

    macro_rules! flush {
        () => {
            if !buf.is_empty() {
                runs.push(Run::new(std::mem::take(&mut buf), buf_font));
            }
        };
    }

    while i < chars.len() {
        let c = chars[i];
        if c != '\\' {
            if font != buf_font {
                flush!();
                buf_font = font;
            }
            buf.push(c);
            i += 1;
            continue;
        }
        // escape sequence
        i += 1;
        if i >= chars.len() {
            buf.push('\\');
            break;
        }
        let e = chars[i];
        i += 1;
        match e {
            'f' => {
                // \fX font switch; \f(xx two-char; \fP previous
                if i < chars.len() && chars[i] == '(' {
                    i += 1;
                    if i + 1 < chars.len() {
                        let n = chars[i];
                        i += 2;
                        set_font(n, &mut font, &mut prev);
                    }
                } else if i < chars.len() {
                    let n = chars[i];
                    i += 1;
                    set_font(n, &mut font, &mut prev);
                }
            }
            'F' => {
                // \F font (groff extension, same as \f)
                if i < chars.len() {
                    let n = chars[i];
                    i += 1;
                    set_font(n, &mut font, &mut prev);
                }
            }
            '(' => {
                // \(xx two-char escape
                if i + 1 < chars.len() {
                    let code: String = chars[i..i + 2].iter().collect();
                    i += 2;
                    if let Some(ch) = escape_char(&code) {
                        if font != buf_font {
                            flush!();
                            buf_font = font;
                        }
                        buf.push(ch);
                    }
                }
            }
            '*' => {
                // \*(xx string or \*x single-char
                let name = if i < chars.len() && chars[i] == '(' {
                    i += 1;
                    if i + 1 < chars.len() {
                        let n: String = chars[i..i + 2].iter().collect();
                        i += 2;
                        n
                    } else {
                        String::new()
                    }
                } else if i < chars.len() {
                    let n = chars[i].to_string();
                    i += 1;
                    n
                } else {
                    String::new()
                };
                if let Some(val) = strings.get(&name) {
                    // recursively expand the string value
                    let sub = expand(val, strings);
                    for r in sub {
                        if r.font != buf_font {
                            flush!();
                            buf_font = r.font;
                        }
                        buf.push_str(&r.text);
                    }
                }
            }
            '[' => {
                // \*[name] long string name — rare; skip brackets content
                if let Some(close) = chars[i..].iter().position(|&c| c == ']') {
                    i += close + 1;
                } else {
                    i = chars.len();
                }
            }
            '%' | '&' | '!' | '0' | '|' | '^' | '~' | ' ' | 'c' | 'z' | 'E' | 'p' | 't' => {
                // zero-width / spacing / continue / tab / break requests.
                // \p = break: emit paragraph marker via newline? we treat as space.
                if e == 't' {
                    buf.push('\t');
                } else if e == ' ' || e == '~' || e == '|' || e == '^' || e == '0' {
                    buf.push(' ');
                }
                // others: nothing
            }
            '-' => {
                buf.push('-');
            }
            'e' => buf.push('\\'),
            '\\' => buf.push('\\'),
            's' => {
                // \sN or \s(NN size change — ignore size, consume arg
                if i < chars.len() && chars[i] == '(' {
                    // \s(xx — skip 2 chars
                    i = (i + 2).min(chars.len());
                } else {
                    // skip digits/sign
                    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '-') {
                        i += 1;
                    }
                }
            }
            'd' | 'u' | 'D' | 'U' | 'h' | 'H' | 'k' | 'l' | 'L' | 'w' | 'W' | 'x' | 'X' | 'o'
            | 'n' | 'N' | 'v' | 'V' | 'y' | 'Y' | 'Z' => {
                // positioning/number escapes: consume their quoted/delim arg
                consume_delimited(&chars, &mut i);
                if e == 'n' {
                    // \n(xy register — emit nothing outside conditionals
                }
            }
            'b' => {
                // \b'...' overstrike — emit content plainly
                consume_delimited_emit(&chars, &mut i, &mut buf);
            }
            'a' => buf.push('\x07'),
            'r' => {} // reverse — ignore
            'R' => {} // not reverse — ignore
            other => {
                // unknown escape: emit the char literally
                buf.push(other);
            }
        }
    }
    flush!();
    runs
}

fn set_font(n: char, font: &mut Font, prev: &mut Font) {
    let f = match n {
        'P' => {
            let p = *prev;
            *prev = *font;
            p
        }
        '1' | 'B' | 'b' => Font::B,
        '2' | 'I' | 'i' => Font::I,
        '3' | 'R' | 'r' => Font::R,
        '4' => Font::B, // groff: 4 = bold-italic ~ bold
        _ => *font,
    };
    if n != 'P' {
        *prev = *font;
    }
    *font = f;
}

fn escape_char(code: &str) -> Option<char> {
    Some(match code {
        "em" => '—',
        "en" => '–',
        "hy" => '-',
        "mi" => '-',
        "bu" => '•',
        "co" => '©',
        "rg" => '®',
        "de" => '°',
        "dg" => '†',
        "dd" => '‡',
        "+-" => '±',
        "12" => '½',
        "14" => '¼',
        "34" => '¾',
        "mu" => 'µ',
        "sq" => '□',
        "lq" => '“',
        "rq" => '”',
        "aq" => '\'',
        "ga" => '`',
        "dq" => '"',
        "ua" => '↑',
        "da" => '↓',
        "->" => '→',
        "<-" => '←',
        "<->" => '↔',
        "==" => '≡',
        "~=" => '≈',
        "!=" => '≠',
        "<=" => '≤',
        ">=" => '≥',
        "pt" => '·',
        "ct" => '¢',
        "Po" => '£',
        "Ye" => '¥',
        "eu" => '€',
        "or" => '|',
        "sl" => '/',
        "bs" => '\\',
        "ul" => '_',
        "aa" => 'ª',
        "tm" => '™',
        "no" => '№',
        "S1" => '¹',
        "S2" => '²',
        "S3" => '³',
        _ => return None,
    })
}

/// Consume a delimited escape argument: `\x'..'`, `\x".."`, `\x n`, `\x(nn`, `\x nnn`.
fn consume_delimited(chars: &[char], i: &mut usize) {
    if *i >= chars.len() {
        return;
    }
    let d = chars[*i];
    *i += 1;
    if d == '\'' || d == '"' || d == '`' {
        // consume until matching close
        while *i < chars.len() && chars[*i] != d {
            *i += 1;
        }
        *i = (*i + 1).min(chars.len());
    } else if d == '(' {
        *i = (*i + 2).min(chars.len());
    } else {
        // single arg char(s): digits or one char
        while *i < chars.len() && chars[*i].is_ascii_digit() {
            *i += 1;
        }
        if *i < chars.len() && !chars[*i - 1].is_ascii_digit() && d != ' ' {
            // consumed nothing numeric — treat d as the arg already consumed
        }
    }
}

/// Like consume_delimited but appends inner content to buf.
fn consume_delimited_emit(chars: &[char], i: &mut usize, buf: &mut String) {
    if *i >= chars.len() {
        return;
    }
    let d = chars[*i];
    *i += 1;
    if d == '\'' || d == '"' || d == '`' {
        while *i < chars.len() && chars[*i] != d {
            buf.push(chars[*i]);
            *i += 1;
        }
        *i = (*i + 1).min(chars.len());
    } else {
        consume_delimited(chars, i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(runs: &[Run]) -> String {
        runs.iter().map(|r| r.text.as_str()).collect()
    }

    #[test]
    fn plain_text_passthrough() {
        // Arrange + Act
        let runs = expand("hello world", &Strings::new());
        // Assert
        assert_eq!(text(&runs), "hello world");
        assert_eq!(runs[0].font, Font::R);
    }

    #[test]
    fn font_escape_switches() {
        // Arrange + Act
        let runs = expand(r"a \fBbold\fP back", &Strings::new());
        // Assert
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].text, "a ");
        assert_eq!(runs[1].text, "bold");
        assert_eq!(runs[1].font, Font::B);
        assert_eq!(runs[2].font, Font::R);
    }

    #[test]
    fn paren_escapes_map() {
        // Arrange + Act
        let runs = expand(r"it\(aqs \(em dash \(bu bullet", &Strings::new());
        // Assert
        let t = text(&runs);
        assert!(t.contains('\''));
        assert!(t.contains('—'));
        assert!(t.contains('•'));
    }

    #[test]
    fn string_reference_expands() {
        // Arrange
        let mut s = Strings::new();
        s.insert("Aq".into(), "'".into());
        // Act
        let runs = expand(r"don\*(Aqt", &s);
        // Assert
        assert_eq!(text(&runs), "don't");
    }

    #[test]
    fn dash_and_zero_width() {
        // Arrange + Act
        let runs = expand(r"foo\-bar\%baz", &Strings::new());
        // Assert — \- → -, \% → nothing
        assert_eq!(text(&runs), "foo-barbaz");
    }

    #[test]
    fn overstrike_emits_content() {
        // Arrange + Act
        let runs = expand(r"\b'bold' text", &Strings::new());
        // Assert
        assert_eq!(text(&runs), "bold text");
    }
}
