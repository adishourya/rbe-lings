// Practises: raw identifiers: `r#name` uses a keyword as an ordinary name, e.g. to call into
// code written for an older edition in which that word wasn't a keyword yet.
// RBE: Compatibility → Raw identifiers
//
// TODO: the module `legacy` is fine; everything that uses it fails to compile, because `try`
// (2018) and `gen` (2024) became keywords, and `type`, `match`, `async` always were.
// Fix the four functions below with raw identifiers. Don't change `legacy`.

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

fn try_both(a: i32, b: i32) -> Option<i32> {
    Some(legacy::try(a)? + legacy::try(b)?)
}

fn two_steps(seed: u32) -> u32 {
    legacy::gen(legacy::gen(seed))
}

fn describe(token: &legacy::Token) -> String {
    format!("{} (matched: {})", token.type, token.match)
}

// Count the tokens of type "async".
fn count_async(tokens: &[legacy::Token]) -> usize {
    let async = "async";
    tokens.iter().filter(|t| t.type == async).count()
}

fn main() {
    let token = legacy::Token {
        type: "ident",
        match: true,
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
        assert_eq!(two_steps(1), 1_103_515_245u32.wrapping_mul(1_103_527_590).wrapping_add(12_345));
    }

    #[test]
    fn fields() {
        let tokens = [
            legacy::Token { r#type: "async", r#match: false },
            legacy::Token { r#type: "ident", r#match: true },
            legacy::Token { r#type: "async", r#match: true },
        ];
        assert_eq!(describe(&tokens[1]), "ident (matched: true)");
        assert_eq!(count_async(&tokens), 2);
    }
}
