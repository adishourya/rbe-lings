// TODO: make it compile by adding lifetimes, and only where they're needed. Don't make new texts.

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
