struct Wrapper<T>(T);

// One definition, and the compiler stamps out a copy for every `T` it is called with.
fn wrap<T>(value: T) -> Wrapper<T> {
    Wrapper(value)
}

fn unwrap<T>(w: Wrapper<T>) -> T {
    w.0
}

fn empty_wrappers<T>() -> Vec<Wrapper<T>> {
    Vec::new()
}

fn parse_and_count() -> String {
    // `parse` is generic over its output type, so the turbofish picks what to parse into.
    let n = "42".parse::<u8>().unwrap();
    let none = empty_wrappers::<char>();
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
