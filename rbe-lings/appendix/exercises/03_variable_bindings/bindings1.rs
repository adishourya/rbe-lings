// Practises: bindings are immutable by default; `mut` opts in.
// RBE: Variable Bindings → Mutability
//
// TODO: make it compile. Change as little as possible.

fn count_up(n: u32) -> u32 {
    let total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

fn main() {
    println!("{}", count_up(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_up(10), 55);
        assert_eq!(count_up(0), 0);
    }
}
