//! Fixed width text wrapping helpers behind the `lwrap` command line tool.

pub mod wrap;

pub use wrap::{wrap_line, WrapError, WrapOptions};
