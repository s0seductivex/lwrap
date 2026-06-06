use lwrap::wrap::{wrap_line, WrapError, WrapOptions};

fn options(width: usize) -> WrapOptions {
    WrapOptions::new(width).expect("width accepted")
}

#[test]
fn words_are_never_split_by_default() {
    let lines = wrap_line("alpha beta gamma delta", &options(11));
    assert_eq!(lines, vec!["alpha beta", "gamma delta"]);
}

#[test]
fn short_words_fill_the_budget() {
    let lines = wrap_line("aa bb cc dd", &options(8));
    assert_eq!(lines, vec!["aa bb cc", "dd"]);
}

#[test]
fn zero_width_is_rejected() {
    assert_eq!(WrapOptions::new(0), Err(WrapError::ZeroWidth));
}

#[test]
fn default_is_seventy_two_columns() {
    assert_eq!(WrapOptions::default().width(), 72);
}
