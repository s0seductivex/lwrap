//! Word wrapping primitives.

use std::fmt;

/// Reasons a width can be rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrapError {
    /// Width must be at least one column.
    ZeroWidth,
    /// Width above the internal limit is refused.
    WidthTooLarge { width: usize },
}

impl fmt::Display for WrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WrapError::ZeroWidth => write!(f, "width must be at least 1"),
            WrapError::WidthTooLarge { width } => write!(f, "width {width} is too large"),
        }
    }
}

impl std::error::Error for WrapError {}

/// Knobs for the wrapping pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapOptions {
    width: usize,
}

impl WrapOptions {
    /// Build options with a validated width.
    pub fn new(width: usize) -> Result<Self, WrapError> {
        if width == 0 {
            return Err(WrapError::ZeroWidth);
        }
        if width > 1000 {
            return Err(WrapError::WidthTooLarge { width });
        }
        Ok(Self { width })
    }

    /// Column budget for every output line.
    pub fn width(&self) -> usize {
        self.width
    }
}

impl Default for WrapOptions {
    fn default() -> Self {
        Self { width: 72 }
    }
}

/// Wrap a single line, splitting on whitespace only.
pub fn wrap_line(line: &str, options: &WrapOptions) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for word in line.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.chars().count() + 1 + word.chars().count() <= options.width() {
            current.push(' ');
            current.push_str(word);
        } else {
            out.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}
