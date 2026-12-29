// The bound tells the compiler what it may do with an `F`: call it with an `i32`.
fn apply<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(10)
}

// Two type parameters, so each closure keeps its own anonymous type.
fn pick<F, G>(first: F, second: G, use_first: bool) -> i32
where
    F: Fn() -> i32,
    G: Fn() -> i32,
{
    if use_first { first() } else { second() }
}

fn double(n: i32) -> i32 {
    2 * n
}

fn main() {
    let x = 7;
    println!("{}", apply(|n| n + x));
    println!("{}", apply(double));
    println!("{}", pick(|| 1, || 2, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies() {
        assert_eq!(apply(|n| n + 1), 11);
        assert_eq!(apply(double), 20);
        assert_eq!(apply(i32::abs), 10);
    }

    #[test]
    fn picks() {
        assert_eq!(pick(|| 1, || 2, true), 1);
        assert_eq!(pick(|| 1, || 2, false), 2);
    }
}
