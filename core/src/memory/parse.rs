//! Reading memory blocks from a file or from any text (a pasted chat reply works too).
//!
//! The header and footer lines follow schema section 1 exactly:
//!
//! ```text
//! ===== STUDY-TIME-MEMORY | BLOCK: L05 | REV: 1 =====
//! ===== END BLOCK: L05 =====
//! ```
//!
//! Inside a block every line is `key: value`, split on the first `": "`.
//! Parsing never fails: problems are returned as [`ParseIssue`]s so the validator
//! can turn them into numbered rules with line numbers.

use serde::Serialize;

const HEADER_PREFIX: &str = "===== STUDY-TIME-MEMORY | BLOCK: ";
const FOOTER_PREFIX: &str = "===== END BLOCK: ";
const FENCE_SUFFIX: &str = " =====";

/// One `key: value` line inside a block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub key: String,
    pub value: String,
    /// 1-based line number in the source text.
    pub line_no: usize,
}

impl Line {
    /// The canonical text of the line.
    pub fn text(&self) -> String {
        if self.value.is_empty() {
            format!("{}:", self.key)
        } else {
            format!("{}: {}", self.key, self.value)
        }
    }
}

/// A block as found in the text, before any typing or validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RawBlock {
    pub name: String,
    /// The REV as written. `None` when it is not a whole number.
    pub rev: Option<u32>,
    pub rev_text: String,
    pub lines: Vec<Line>,
    /// Lines inside the block that are not `key: value` (kept so nothing is lost).
    pub bad_lines: Vec<(usize, String)>,
    pub header_line: usize,
    pub footer_line: Option<usize>,
    /// The name written on the footer, when it differs from the header.
    pub footer_name: Option<String>,
}

impl RawBlock {
    pub fn is_closed(&self) -> bool {
        self.footer_line.is_some()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().find(|l| l.key == key).map(|l| l.value.as_str())
    }

    pub fn header_text(&self) -> String {
        format!(
            "{HEADER_PREFIX}{} | REV: {}{FENCE_SUFFIX}",
            self.name, self.rev_text
        )
    }

    pub fn footer_text(&self) -> String {
        format!("{FOOTER_PREFIX}{}{FENCE_SUFFIX}", self.name)
    }

    /// The block as canonical text: header, every line, footer.
    pub fn to_text(&self) -> String {
        let mut s = self.header_text();
        s.push('\n');
        for l in &self.lines {
            s.push_str(&l.text());
            s.push('\n');
        }
        s.push_str(&self.footer_text());
        s.push('\n');
        s
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ParseIssueKind {
    /// A footer with no open block.
    StrayFooter,
    /// A header line that starts like a header but is malformed.
    MalformedHeader,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParseIssue {
    pub kind: ParseIssueKind,
    pub line_no: usize,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Parsed {
    pub blocks: Vec<RawBlock>,
    pub issues: Vec<ParseIssue>,
    /// Non-blank lines outside every block, with line numbers (code fences excluded).
    pub outside: Vec<(usize, String)>,
}

impl Parsed {
    /// Total `key: value` and bad lines held in blocks.
    pub fn block_line_count(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| b.lines.len() + b.bad_lines.len())
            .sum()
    }
}

fn parse_header(t: &str) -> Option<Result<(String, String), ()>> {
    let rest = t.strip_prefix(HEADER_PREFIX)?;
    let Some(rest) = rest.strip_suffix(FENCE_SUFFIX) else {
        return Some(Err(()));
    };
    let Some((name, rev)) = rest.split_once(" | REV: ") else {
        return Some(Err(()));
    };
    let name = name.trim();
    if name.is_empty() || name.contains(' ') {
        return Some(Err(()));
    }
    Some(Ok((name.to_string(), rev.trim().to_string())))
}

fn parse_footer(t: &str) -> Option<String> {
    let rest = t.strip_prefix(FOOTER_PREFIX)?;
    let name = rest.strip_suffix(FENCE_SUFFIX).unwrap_or(rest);
    Some(name.trim().to_string())
}

/// Split a `key: value` line on the first `": "`. A line ending in `:` is a key with a blank value.
pub fn split_key_value(t: &str) -> Option<(String, String)> {
    if let Some((k, v)) = t.split_once(": ") {
        let k = k.trim();
        if is_key(k) {
            return Some((k.to_string(), v.trim_end().to_string()));
        }
        return None;
    }
    if let Some(k) = t.strip_suffix(':') {
        let k = k.trim();
        if is_key(k) {
            return Some((k.to_string(), String::new()));
        }
    }
    None
}

fn is_key(k: &str) -> bool {
    !k.is_empty()
        && k.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && k.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
}

fn is_fence(t: &str) -> bool {
    t.starts_with("```") || t.starts_with("~~~")
}

/// Parse every block in `text`.
pub fn parse(text: &str) -> Parsed {
    let mut out = Parsed::default();
    let mut current: Option<RawBlock> = None;

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        // Tolerate indentation and a trailing CR from Windows files or chat code blocks.
        let t = raw.trim();

        if let Some(h) = parse_header(t) {
            match h {
                Ok((name, rev_text)) => {
                    if let Some(open) = current.take() {
                        out.blocks.push(open); // left without a footer
                    }
                    current = Some(RawBlock {
                        rev: rev_text.parse::<u32>().ok(),
                        name,
                        rev_text,
                        lines: Vec::new(),
                        bad_lines: Vec::new(),
                        header_line: line_no,
                        footer_line: None,
                        footer_name: None,
                    });
                }
                Err(()) => out.issues.push(ParseIssue {
                    kind: ParseIssueKind::MalformedHeader,
                    line_no,
                    text: t.to_string(),
                }),
            }
            continue;
        }

        if let Some(name) = parse_footer(t) {
            match current.take() {
                Some(mut b) => {
                    b.footer_line = Some(line_no);
                    if name != b.name {
                        b.footer_name = Some(name);
                    }
                    out.blocks.push(b);
                }
                None => out.issues.push(ParseIssue {
                    kind: ParseIssueKind::StrayFooter,
                    line_no,
                    text: t.to_string(),
                }),
            }
            continue;
        }

        match current.as_mut() {
            Some(b) => {
                if t.is_empty() || is_fence(t) {
                    continue;
                }
                match split_key_value(t) {
                    Some((key, value)) => b.lines.push(Line { key, value, line_no }),
                    None => b.bad_lines.push((line_no, t.to_string())),
                }
            }
            None => {
                if !t.is_empty() && !is_fence(t) {
                    out.outside.push((line_no, raw.trim_end().to_string()));
                }
            }
        }
    }
    if let Some(open) = current.take() {
        out.blocks.push(open);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_block_in_chat_text() {
        let text = "Here is the memory:\n```\n===== STUDY-TIME-MEMORY | BLOCK: L01 | REV: 2 =====\nL01.title: Intro: basics\n===== END BLOCK: L01 =====\n```\nThanks";
        let p = parse(text);
        assert_eq!(p.blocks.len(), 1);
        let b = &p.blocks[0];
        assert_eq!(b.name, "L01");
        assert_eq!(b.rev, Some(2));
        assert_eq!(b.get("L01.title"), Some("Intro: basics"));
        assert_eq!(p.outside.len(), 2);
        assert!(b.is_closed());
    }

    #[test]
    fn missing_footer_closes_at_next_header() {
        let text = "===== STUDY-TIME-MEMORY | BLOCK: L01 | REV: 1 =====\nL01.title: A\n===== STUDY-TIME-MEMORY | BLOCK: L02 | REV: 1 =====\nL02.title: B\n===== END BLOCK: L02 =====\n";
        let p = parse(text);
        assert_eq!(p.blocks.len(), 2);
        assert!(!p.blocks[0].is_closed());
        assert!(p.blocks[1].is_closed());
    }

    #[test]
    fn key_value_split() {
        assert_eq!(split_key_value("a.b: x: y"), Some(("a.b".into(), "x: y".into())));
        assert_eq!(split_key_value("a.b:"), Some(("a.b".into(), "".into())));
        assert_eq!(split_key_value("not a key: v"), None);
        assert_eq!(split_key_value("just text"), None);
    }
}
