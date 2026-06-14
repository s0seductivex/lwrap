//! Fixed width text wrapping helpers behind the `lwrap` command line tool.
//!
//! The crate is intentionally dependency free: [`wrap::wrap_line`] is the whole
//! engine, and the binary only adds argument parsing and buffered IO.

pub mod wrap;

pub use wrap::{wrap_line, wrap_text, WrapError, WrapOptions, MAX_WIDTH};
