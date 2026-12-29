// Practises: generic functions, and the turbofish `f::<T>()` for when the type can't be inferred.
// RBE: Generics → Functions

struct Wrapper<T>(T);

// TODO (1): `wrap` and `unwrap` only work for `i32`. Make them generic over `T`.
fn wrap(value: i32) -> Wrapper<i32> {
    Wrapper(value)
}

fn unwrap(w: Wrapper<i32>) -> i32 {
    w.0
}

// Already generic, but `T` only appears in the return type, so nothing in the arguments tells
// the compiler what `T` is: the caller has to say it.
fn empty_wrappers<T>() -> Vec<Wrapper<T>> {
    Vec::new()
}

fn parse_and_count() -> String {
    // TODO (2): neither line compiles: "type annotations needed". Fix both with the turbofish
    // (`name::<Type>()`), not by annotating the `let`. Any number type works for the first,
    // any type at all for the second.
    let n = "42".parse().unwrap();
    let none = empty_wrappers();
    format!("{n} {}", none.len())
}

fn main() {
    println!("{}", unwrap(wrap("generic")));
    println!("{}", parse_and_count());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        assert_eq!(unwrap(wrap(7)), 7);
        assert_eq!(unwrap(wrap("hi")), "hi");
        assert_eq!(unwrap(wrap('x')), 'x');
    }

    #[test]
    fn turbofish() {
        assert_eq!(parse_and_count(), "42 0");
    }
}
