// Pretend this is a crate written for the 2015 edition. Its names are what they are.
mod legacy {
    pub fn r#try(x: i32) -> Option<i32> {
        if x >= 0 { Some(x) } else { None }
    }

    // A tiny pseudo-random number generator step.
    pub fn r#gen(seed: u32) -> u32 {
        seed.wrapping_mul(1_103_515_245).wrapping_add(12_345)
    }

    pub struct Token {
        pub r#type: &'static str,
        pub r#match: bool,
    }
}

// `r#try` names the function; `try` alone would be parsed as the keyword.
fn try_both(a: i32, b: i32) -> Option<i32> {
    Some(legacy::r#try(a)? + legacy::r#try(b)?)
}

fn two_steps(seed: u32) -> u32 {
    legacy::r#gen(legacy::r#gen(seed))
}

fn describe(token: &legacy::Token) -> String {
    format!("{} (matched: {})", token.r#type, token.r#match)
}

// Count the tokens of type "async".
fn count_async(tokens: &[legacy::Token]) -> usize {
    // `async` is a keyword (since 2018), but `r#async` is a perfectly good variable name.
    let r#async = "async";
    tokens.iter().filter(|t| t.r#type == r#async).count()
}

fn main() {
    let token = legacy::Token {
        r#type: "ident",
        r#match: true,
    };
    println!("{}", describe(&token));
    println!("{:?} {}", try_both(1, 2), two_steps(1));
    println!("{}", count_async(&[token]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls() {
        assert_eq!(try_both(1, 2), Some(3));
        assert_eq!(try_both(1, -2), None);
        assert_eq!(
            two_steps(1),
            1_103_515_245u32
                .wrapping_mul(1_103_527_590)
                .wrapping_add(12_345)
        );
    }

    #[test]
    fn fields() {
        let tokens = [
            legacy::Token {
                r#type: "async",
                r#match: false,
            },
            legacy::Token {
                r#type: "ident",
                r#match: true,
            },
            legacy::Token {
                r#type: "async",
                r#match: true,
            },
        ];
        assert_eq!(describe(&tokens[1]), "ident (matched: true)");
        assert_eq!(count_async(&tokens), 2);
    }
}
