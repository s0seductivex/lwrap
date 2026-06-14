//! Word wrapping primitives.
//!
//! Widths are measured in characters, not bytes, so multi-byte input keeps its
//! shape. A line only exceeds the width when a single word is wider than the
//! whole column and long-word breaking is disabled.

use std::fmt;

/// Largest accepted width, mostly to keep accidental giant allocations out.
pub const MAX_WIDTH: usize = 1000;

/// Reasons a width can be rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrapError {
    /// Width must be at least one column.
    ZeroWidth,
    /// Width above [`MAX_WIDTH`] is refused.
    WidthTooLarge { width: usize },
}

impl fmt::Display for WrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WrapError::ZeroWidth => write!(f, "width must be at least 1"),
            WrapError::WidthTooLarge { width } => {
                write!(f, "width {width} exceeds the {MAX_WIDTH} column limit")
            }
        }
    }
}

impl std::error::Error for WrapError {}

/// Knobs for the wrapping pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapOptions {
    width: usize,
    break_long_words: bool,
}

impl WrapOptions {
    /// Build options with a validated width.
    pub fn new(width: usize) -> Result<Self, WrapError> {
        if width == 0 {
            return Err(WrapError::ZeroWidth);
        }
        if width > MAX_WIDTH {
            return Err(WrapError::WidthTooLarge { width });
        }
        Ok(Self { width, break_long_words: false })
    }

    /// Column budget for every output line.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Whether words wider than the column are split.
    pub fn break_long_words(&self) -> bool {
        self.break_long_words
    }

    /// Return the same options with long-word splitting toggled.
    pub fn with_break_long_words(mut self, yes: bool) -> Self {
        self.break_long_words = yes;
        self
    }
}

impl Default for WrapOptions {
    fn default() -> Self {
        Self { width: 72, break_long_words: false }
    }
}

fn char_len(text: &str) -> usize {
    text.chars().count()
}

fn byte_offset(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map(|(index, _)| index)
        .unwrap_or(text.len())
}

fn flush(out: &mut Vec<String>, current: &mut String, indent: &str) {
    if !current.is_empty() {
        out.push(format!("{indent}{current}"));
        current.clear();
    }
}

fn push_word(
    out: &mut Vec<String>,
    current: &mut String,
    indent: &str,
    word: &str,
    budget: usize,
    break_long: bool,
) {
    let width = char_len(word);
    if width <= budget {
        if current.is_empty() {
            current.push_str(word);
        } else if char_len(current) + 1 + width <= budget {
            current.push(' ');
            current.push_str(word);
        } else {
            flush(out, current, indent);
            current.push_str(word);
        }
        return;
    }

    if !break_long {
        flush(out, current, indent);
        out.push(format!("{indent}{word}"));
        return;
    }

    flush(out, current, indent);
    let mut rest = word;
    while char_len(rest) > budget {
        let cut = byte_offset(rest, budget);
        let (head, tail) = rest.split_at(cut);
        out.push(format!("{indent}{head}"));
        rest = tail;
    }
    current.push_str(rest);
}

/// Wrap a single line, keeping its leading spaces as an indent.
///
/// Empty input yields one empty line so blank lines survive a round trip.
pub fn wrap_line(line: &str, options: &WrapOptions) -> Vec<String> {
    let trimmed = line.trim_end();
    if trimmed.is_empty() {
        return vec![String::new()];
    }
    let indent_len = trimmed.chars().take_while(|c| *c == ' ').count();
    let indent: String = trimmed.chars().take(indent_len).collect();
    let body = &trimmed[byte_offset(trimmed, indent_len)..];
    let budget = options.width.saturating_sub(indent_len).max(1);

    let mut out = Vec::new();
    let mut current = String::new();
    for word in body.split_whitespace() {
        push_word(
            &mut out,
            &mut current,
            &indent,
            word,
            budget,
            options.break_long_words,
        );
    }
    if !current.is_empty() {
        out.push(format!("{indent}{current}"));
    } else if out.is_empty() {
        out.push(indent);
    }
    out
}

/// Wrap every line of a multi-line document.
pub fn wrap_text(text: &str, options: &WrapOptions) -> Vec<String> {
    let mut lines = Vec::new();
    for line in text.lines() {
        lines.extend(wrap_line(line, options));
    }
    lines
}
