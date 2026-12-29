// Practises: `for` over ranges, `.iter().enumerate()`, `while`, and `loop` with `break value`.
// Python: `range`, `enumerate`, `while`, `while True` + `break`.
// Lesson: Start here → Loops and `match`. RBE: Flow of Control.
//
// Each function shows the Python it should match. Replace each `todo!()` with a Rust loop.

fn sum_to(n: u32) -> u32 {
    // Python:
    //     total = 0
    //     for i in range(1, n + 1):
    //         total += i
    //     return total
    // TODO
    todo!()
}

fn numbered(items: &[&str]) -> Vec<String> {
    // Python:
    //     out = []
    //     for i, item in enumerate(items):
    //         out.append(f"{i}: {item}")
    //     return out
    // TODO: start with `let mut out = Vec::new();` and use `out.push(...)`.
    todo!()
}

fn halvings(mut n: u32) -> u32 {
    // How many times can you halve n (integer division) before it reaches 0?
    // Python:
    //     count = 0
    //     while n > 0:
    //         n //= 2
    //         count += 1
    //     return count
    // TODO
    todo!()
}

fn first_power_over(base: u64, limit: u64) -> u64 {
    // Python:
    //     x = 1
    //     while True:
    //         x *= base
    //         if x > limit:
    //             break
    //     return x
    // TODO: use `loop` and hand the value out with `break x`.
    todo!()
}

fn main() {
    println!("{}", sum_to(10));
    println!("{:?}", numbered(&["tea", "toast"]));
    println!("{}", halvings(8));
    println!("{}", first_power_over(3, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_to(10), 55);
        assert_eq!(sum_to(0), 0);
    }

    #[test]
    fn numbers_items() {
        assert_eq!(numbered(&["tea", "toast"]), vec!["0: tea", "1: toast"]);
        assert!(numbered(&[]).is_empty());
    }

    #[test]
    fn counts_halvings() {
        assert_eq!(halvings(8), 4);
        assert_eq!(halvings(1), 1);
        assert_eq!(halvings(0), 0);
    }

    #[test]
    fn finds_power() {
        assert_eq!(first_power_over(3, 100), 243);
        assert_eq!(first_power_over(2, 1), 2);
    }
}
