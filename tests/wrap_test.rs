use lwrap::wrap::{wrap_line, wrap_text, WrapError, WrapOptions, MAX_WIDTH};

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
fn long_word_overflows_when_breaking_is_off() {
    let lines = wrap_line("keep supercalifragilistic here", &options(10));
    assert_eq!(lines, vec!["keep", "supercalifragilistic", "here"]);
}

#[test]
fn long_word_is_split_when_breaking_is_on() {
    let opts = options(4).with_break_long_words(true);
    let lines = wrap_line("abcdefgh", &opts);
    assert_eq!(lines, vec!["abcd", "efgh"]);
}

#[test]
fn indentation_is_preserved() {
    let lines = wrap_line("    one two three", &options(11));
    assert_eq!(lines, vec!["    one two", "    three"]);
}

#[test]
fn blank_lines_survive() {
    let lines = wrap_text("one\n\ntwo", &options(20));
    assert_eq!(lines, vec!["one", "", "two"]);
}

#[test]
fn word_at_exact_budget_is_not_split() {
    let lines = wrap_line("abcde fghij", &options(5));
    assert_eq!(lines, vec!["abcde", "fghij"]);
}

#[test]
fn trailing_spaces_are_trimmed() {
    let lines = wrap_line("hello   ", &options(20));
    assert_eq!(lines, vec!["hello"]);
}

#[test]
fn zero_width_is_rejected() {
    assert_eq!(WrapOptions::new(0), Err(WrapError::ZeroWidth));
}

#[test]
fn huge_width_is_rejected() {
    assert_eq!(
        WrapOptions::new(MAX_WIDTH + 1),
        Err(WrapError::WidthTooLarge { width: MAX_WIDTH + 1 })
    );
}

#[test]
fn default_is_seventy_two_columns() {
    let opts = WrapOptions::default();
    assert_eq!(opts.width(), 72);
    assert!(!opts.break_long_words());
}
