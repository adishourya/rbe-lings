// Practises: diverging functions (`-> !`), and how `!` (from `panic!`, `continue`, `loop {}`)
// fits wherever a value of any type is expected.
// RBE: Functions → Diverging functions

// TODO: `parse_or_bail` doesn't compile: its `Err` arm has type `()`, because `bail` "returns"
// `()`. But `bail` never returns. Say so in its signature.
fn bail(msg: &str) {
    panic!("{msg}");
}

fn parse_or_bail(s: &str) -> u32 {
    match s.parse() {
        Ok(n) => n,
        Err(_) => bail("not a number"),
    }
}

// The sum of the odd numbers below `up_to`.
fn sum_odd_numbers(up_to: u32) -> u32 {
    let mut acc = 0;
    for i in 0..up_to {
        // TODO: even numbers should skip to the next iteration. `continue` has type `!`, so it is
        // allowed in an arm where a `u32` is expected.
        let addition: u32 = match i % 2 == 1 {
            true => i,
            false => todo!(),
        };
        acc += addition;
    }
    acc
}

fn main() {
    println!("{}", parse_or_bail("42"));
    println!("{}", sum_odd_numbers(9));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_or_bail("7"), 7);
    }

    #[test]
    #[should_panic(expected = "not a number")]
    fn bails() {
        parse_or_bail("seven");
    }

    #[test]
    fn odd_sum() {
        assert_eq!(sum_odd_numbers(9), 1 + 3 + 5 + 7);
        assert_eq!(sum_odd_numbers(0), 0);
    }
}
