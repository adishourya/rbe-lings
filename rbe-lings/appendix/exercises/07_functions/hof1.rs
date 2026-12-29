// Practises: higher-order functions: replacing a loop with a chain of iterator adaptors that
// take closures (`take_while`, `filter`, `map`, `sum`).
// RBE: Functions → Higher Order Functions

fn is_odd(n: u32) -> bool {
    n % 2 == 1
}

// The sum of all numbers `n` whose square is odd and below `upper`, the imperative way.
fn imperative(upper: u32) -> u32 {
    let mut acc = 0;
    for n in 0.. {
        let n_squared = n * n;
        if n_squared >= upper {
            break;
        } else if is_odd(n_squared) {
            acc += n;
        }
    }
    acc
}

// TODO: the same, as one expression: start from the endless range `(0..)`, then `take_while`,
// `filter` and `sum`. No `mut`, no loop. (You can pass `is_odd` itself, or call it in a closure.)
fn functional(upper: u32) -> u32 {
    todo!()
}

// TODO: the sum of the squares of the even numbers in `xs`, again as a single chain.
// `iter()` yields `&u32`: destructure with `|&x|` or use `.copied()`.
fn sum_of_even_squares(xs: &[u32]) -> u32 {
    todo!()
}

fn main() {
    println!("imperative: {}", imperative(1000));
    println!("functional: {}", functional(1000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_answer() {
        for upper in [0, 1, 2, 10, 1000, 123_456] {
            assert_eq!(functional(upper), imperative(upper), "upper = {upper}");
        }
    }

    #[test]
    fn even_squares() {
        assert_eq!(sum_of_even_squares(&[1, 2, 3, 4]), 4 + 16);
        assert_eq!(sum_of_even_squares(&[]), 0);
    }
}
