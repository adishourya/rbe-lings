// Practises: `format!` with positional, named and implicit (captured) arguments.
// RBE: Formatted print
//
// `format!` works like `println!` but returns a `String` instead of printing it.
// TODO: fill in the `todo!()`s so the tests pass.

fn positional(a: &str, b: &str) -> String {
    // Should return "<b> loves <a>, and <a> loves <b>"; use `{0}` and `{1}`.
    todo!()
}

fn named(subject: &str) -> String {
    // Should return "the quick brown fox"; use a named argument: `{adj}` with `adj = "quick brown"`.
    todo!()
}

fn padded(n: u32) -> String {
    // Right-align `n` in a field 5 wide, padded with zeros: 42 -> "00042".
    todo!()
}

fn captured(width: usize) -> String {
    // Right-align the word "hi" in a field `width` wide, padded with spaces.
    // Variables in scope can be captured directly: `{word:>width$}`.
    let word = "hi";
    todo!()
}

fn main() {
    format!("{}", positional("Alice", "Bob"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positional_args() {
        assert_eq!(
            positional("Alice", "Bob"),
            "Bob loves Alice, and Alice loves Bob"
        );
    }

    #[test]
    fn named_args() {
        assert_eq!(named("fox"), "the quick brown fox");
    }

    #[test]
    fn zero_padding() {
        assert_eq!(padded(42), "00042");
        assert_eq!(padded(123456), "123456");
    }

    #[test]
    fn captured_width() {
        assert_eq!(captured(5), "   hi");
    }
}
