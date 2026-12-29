// Practises: `if let` (with `else`) for matching a single pattern, including on enums that
// don't implement `PartialEq`.
// RBE: Flow of Control → if let

enum Token {
    Space,
    Comma,
    Number(u32),
}

fn describe(maybe: Option<i32>) -> String {
    // TODO: use `if let Some(n) = maybe { ... } else { ... }`: "got n" or "got nothing".
    todo!()
}

fn count_commas(tokens: &[Token]) -> usize {
    let mut count = 0;
    for token in tokens {
        // TODO: this doesn't compile: `Token` doesn't implement `PartialEq`, so `==` isn't
        // available. Use `if let` to check for `Token::Comma` instead.
        if *token == Token::Comma {
            count += 1;
        }
    }
    count
}

fn sum_numbers(tokens: &[Token]) -> u32 {
    let mut total = 0;
    // TODO: add up the values inside every `Token::Number`, using `if let` in a `for` loop.
    total
}

fn main() {
    let tokens = [
        Token::Number(1),
        Token::Comma,
        Token::Space,
        Token::Number(2),
    ];
    println!(
        "{} {} {}",
        describe(Some(3)),
        count_commas(&tokens),
        sum_numbers(&tokens)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        assert_eq!(describe(Some(3)), "got 3");
        assert_eq!(describe(None), "got nothing");
    }

    #[test]
    fn tokens() {
        let tokens = [
            Token::Number(10),
            Token::Comma,
            Token::Space,
            Token::Number(5),
            Token::Comma,
        ];
        assert_eq!(count_commas(&tokens), 2);
        assert_eq!(sum_numbers(&tokens), 15);
    }
}
