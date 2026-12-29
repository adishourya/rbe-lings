// Practises: `String` (owned, growable) vs `&str` (a borrowed slice); `split_whitespace`,
// `chars`, `rev`, `sort`/`dedup`, `push`/`push_str`, `trim_matches` and `replace`.
// RBE: Std library types → Strings
//
// Fill in the `todo!()`s, then fix the compile error in `shout`.

// "the quick brown fox" -> "fox brown quick the" (any amount of whitespace between words).
fn reverse_words(s: &str) -> String {
    todo!()
}

// The distinct characters, sorted: "hello" -> "ehlo". Collect into a Vec<char> first.
fn sorted_unique_chars(s: &str) -> String {
    todo!()
}

// "abc" -> "a, b, c". Build it with `String::new`, `push` and `push_str`.
fn comma_separated(s: &str) -> String {
    todo!()
}

// Strip surrounding whitespace, then surrounding '!'s, then replace "dog" with "cat".
// "  !!a dog, a dog!! " -> "a cat, a cat"
fn tidy(s: &str) -> String {
    todo!()
}

// TODO: this doesn't compile: `upper` is dropped at the end of the function, so a `&str`
// pointing into it would dangle. Return the owned `String` instead.
fn shout(s: &str) -> &str {
    let upper = s.to_uppercase();
    &upper
}

fn main() {
    println!("{}", reverse_words("one two three"));
    println!("{}", shout("hello"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(reverse_words("the quick  brown\tfox"), "fox brown quick the");
        assert_eq!(reverse_words(""), "");
    }

    #[test]
    fn chars() {
        assert_eq!(sorted_unique_chars("hello"), "ehlo");
        assert_eq!(sorted_unique_chars("banana"), "abn");
        assert_eq!(comma_separated("abc"), "a, b, c");
        assert_eq!(comma_separated("x"), "x");
    }

    #[test]
    fn tidying() {
        assert_eq!(tidy("  !!a dog, a dog!! "), "a cat, a cat");
        assert_eq!(shout("hi"), "HI");
    }
}
