// Practises: closures have anonymous, unique types, so functions take them through generics
// bounded by `Fn`/`FnMut`/`FnOnce`; named functions satisfy the same bounds.
// RBE: Functions → Closures → Type anonymity, Input functions

// TODO: `apply` doesn't compile: an unbounded `F` could be any type at all, so Rust won't let
// you call it. Add a `where` clause saying `F` is called with an `i32` and returns an `i32`.
fn apply<F>(f: F) -> i32 {
    f(10)
}

// TODO: `pick` asks for two arguments of the *same* type `F`. Every closure has its own unique
// type, even two closures with identical code, so the call in `main` and the tests fail. Give
// `second` its own type parameter.
fn pick<F>(first: F, second: F, use_first: bool) -> i32
where
    F: Fn() -> i32,
{
    if use_first { first() } else { second() }
}

// TODO: write a plain function `double` so `apply(double)` works: functions satisfy `Fn`
// bounds too.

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
