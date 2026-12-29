enum Token {
    Space,
    Comma,
    Number(u32),
}

fn describe(maybe: Option<i32>) -> String {
    if let Some(n) = maybe {
        format!("got {n}")
    } else {
        "got nothing".to_string()
    }
}

fn count_commas(tokens: &[Token]) -> usize {
    let mut count = 0;
    for token in tokens {
        // A pattern match needs no `PartialEq`: it inspects the variant directly.
        if let Token::Comma = token {
            count += 1;
        }
    }
    count
}

fn sum_numbers(tokens: &[Token]) -> u32 {
    let mut total = 0;
    for token in tokens {
        if let Token::Number(n) = token {
            total += n;
        }
    }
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
