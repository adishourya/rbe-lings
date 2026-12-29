// Practises: lifetimes in structs and enums: a type that holds a reference needs a lifetime
// parameter, and a value of it can't outlive what it borrows.
// RBE: Scoping rules → Lifetimes → Structs
//
// The types below point into some text instead of copying parts of it.

// TODO (1): "missing lifetime specifier". Give `Excerpt` a lifetime parameter `'a` and use it
// for the reference.
#[derive(Debug, PartialEq)]
struct Excerpt {
    part: &str,
}

// TODO (2): same for the enum: `Word` borrows from the text, `Number` owns its value.
#[derive(Debug, PartialEq)]
enum Token {
    Word(&str),
    Number(i64),
}

// The first sentence (up to and including the first '.'), or the whole text if there is none.
// The result borrows from `text`. (The `'_` says "a lifetime, inferred from the input".)
fn first_sentence(text: &str) -> Excerpt<'_> {
    match text.find('.') {
        Some(i) => Excerpt {
            part: &text[..=i],
        },
        None => Excerpt { part: text },
    }
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        // TODO (3): push `Token::Number(n)` if `word.parse::<i64>()` is `Ok(n)`, and
        // `Token::Word(word)` otherwise.
        todo!()
    }
    out
}

fn main() {
    let text = String::from("Call me Ishmael. Some years ago...");
    let first = first_sentence(&text);
    println!("{first:?}");
    println!("{:?}", tokens("add 2 and 40"));
    // Try it: `drop(text);` here, followed by a use of `first`, doesn't compile.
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
