// GOAL
//   Tell the compiler which reference a result comes from.
//
// DO
//   1. Repair `shorter(a, b)`: add a lifetime to its first line. The result may be either of the
//      two.
//   2. Repair `without_prefix(text, prefix)`: add a lifetime to its first line. The result only
//      ever comes from `text`, so `prefix` doesn't get this lifetime.
//
// RULES
//   - Change only the first lines of the two functions.
//   - Make no new texts: `String`, `to_owned` and `clone` may not be in your code.
//
// PRINTS, when it's right
//   tea
//   12
//
// `rbe` also runs the tests at the bottom of this file.

fn shorter(a: &str, b: &str) -> &str {
    if a.len() <= b.len() { a } else { b }
}

/// The part of `text` after `prefix`, or the whole text if it doesn't begin with that.
fn without_prefix(text: &str, prefix: &str) -> &str {
    match text.strip_prefix(prefix) {
        Some(rest) => rest,
        None => text,
    }
}

fn main() {
    println!("{}", shorter("tea", "cake"));
    println!("{}", without_prefix("EUR 12", "EUR "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(shorter("tea", "cake"), "tea");
        let text = ["EUR", " 12"].concat();
        let rest = {
            let prefix = ["EUR", " "].concat();
            without_prefix(&text, &prefix) // the prefix ends here, the text doesn't
        };
        assert_eq!(rest, "12");
    }
}
