fn is_odd(n: u32) -> bool {
    n % 2 == 1
}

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

fn functional(upper: u32) -> u32 {
    // Iterators are lazy: `(0..)` is endless, but `take_while` stops pulling at the first
    // square that is too big, so only finitely many numbers are ever produced.
    (0..)
        .take_while(|&n| n * n < upper)
        .filter(|&n| is_odd(n * n))
        .sum()
}

fn sum_of_even_squares(xs: &[u32]) -> u32 {
    xs.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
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
