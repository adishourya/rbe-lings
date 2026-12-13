// Practises: `if`/`else` is an expression: every branch must produce a value of the same type.
// RBE: Flow of Control → if/else

fn parity(n: i32) -> &'static str {
    // TODO: "`if` may be missing an `else` clause": without an `else`, what would the value be
    // for odd numbers? Add the branch so odd numbers give "odd".
    let label = if n % 2 == 0 {
        "even"
    };
    label
}

// One step of the Collatz sequence: halve even numbers, map odd n to 3n + 1.
fn collatz_step(n: u64) -> u64 {
    // TODO: one `if`/`else` expression, no `return`.
    todo!()
}

// "negative", "zero", "small" (1 to 9) or "big" (10 and up).
fn size(n: i64) -> &'static str {
    // TODO: an `if` / `else if` / `else` chain.
    todo!()
}

fn main() {
    println!("{} {} {}", parity(7), collatz_step(7), size(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parities() {
        assert_eq!(parity(4), "even");
        assert_eq!(parity(-3), "odd");
    }

    #[test]
    fn collatz() {
        assert_eq!(collatz_step(6), 3);
        assert_eq!(collatz_step(7), 22);
        assert_eq!(collatz_step(1), 4);
    }

    #[test]
    fn sizes() {
        assert_eq!(size(-5), "negative");
        assert_eq!(size(0), "zero");
        assert_eq!(size(9), "small");
        assert_eq!(size(10), "big");
    }
}
