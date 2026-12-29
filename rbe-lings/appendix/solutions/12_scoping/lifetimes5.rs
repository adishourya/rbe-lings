// `Excerpt<'a>` reads "an excerpt that borrows something for `'a`": the compiler won't let an
// `Excerpt` outlive the text it points into.
#[derive(Debug, PartialEq)]
struct Excerpt<'a> {
    part: &'a str,
}

// Only the `Word` variant borrows, but the whole enum carries the lifetime.
#[derive(Debug, PartialEq)]
enum Token<'a> {
    Word(&'a str),
    Number(i64),
}

fn first_sentence(text: &str) -> Excerpt<'_> {
    match text.find('.') {
        Some(i) => Excerpt { part: &text[..=i] },
        None => Excerpt { part: text },
    }
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        match word.parse::<i64>() {
            Ok(n) => out.push(Token::Number(n)),
            Err(_) => out.push(Token::Word(word)),
        }
    }
    out
}

fn main() {
    let text = String::from("Call me Ishmael. Some years ago...");
    let first = first_sentence(&text);
    println!("{first:?}");
    println!("{:?}", tokens("add 2 and 40"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences() {
        let text = String::from("Call me Ishmael. Some years ago...");
        assert_eq!(
            first_sentence(&text),
            Excerpt {
                part: "Call me Ishmael."
            }
        );
        assert_eq!(first_sentence("no dot").part, "no dot");
    }

    #[test]
    fn tokenize() {
        use Token::*;
        assert_eq!(
            tokens("add 2 and 40"),
            [Word("add"), Number(2), Word("and"), Number(40)]
        );
        assert_eq!(tokens("  "), []);
    }
}
