fn reverse_words(s: &str) -> String {
    // `split_whitespace` yields `&str` slices borrowed from `s`; `join` copies them into a new
    // `String`.
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

fn sorted_unique_chars(s: &str) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    chars.sort();
    // `dedup` only removes *adjacent* duplicates, which is why we sort first.
    chars.dedup();
    chars.into_iter().collect()
}

fn comma_separated(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push(c);
    }
    out
}

fn tidy(s: &str) -> String {
    // `trim` and `trim_matches` return slices of the input; only `replace` allocates.
    s.trim().trim_matches('!').replace("dog", "cat")
}

fn shout(s: &str) -> String {
    s.to_uppercase()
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
        assert_eq!(
            reverse_words("the quick  brown\tfox"),
            "fox brown quick the"
        );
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
