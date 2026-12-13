#[cfg(test)]
fn mode() -> &'static str {
    "test"
}

#[cfg(not(test))]
fn mode() -> &'static str {
    "normal"
}

#[cfg(test)]
fn greeting() -> &'static str {
    "hello from a test build"
}

#[cfg(not(test))]
fn greeting() -> &'static str {
    "hello"
}

fn main() {
    // `cargo run` doesn't set `test`, so this prints the `not(test)` versions.
    println!("{} mode: {}", mode(), greeting());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Turns your answer into a bool, so a wrong guess fails the test instead of leaking the answer.
    fn guess(answer: &str) -> bool {
        match answer {
            "true" => true,
            "false" => false,
            _ => panic!("replace \"?\" with \"true\" or \"false\""),
        }
    }

    #[test]
    fn greets() {
        assert_eq!(greeting(), "hello from a test build");
    }

    // Under `cargo test`, both `test` and `debug_assertions` are on, whatever the OS.
    #[test]
    fn predictions() {
        assert_eq!(mode(), "test");
        // `any` needs one true condition: `test` is enough.
        assert_eq!(cfg!(any(test, windows)), guess("true"));
        // `all` needs every one: `not(debug_assertions)` is false.
        assert_eq!(cfg!(all(test, not(debug_assertions))), guess("false"));
        // `any(...)` is true, so its `not` is false.
        assert_eq!(cfg!(not(any(test, debug_assertions))), guess("false"));
        // `any(unix, not(unix))` is true on every system.
        assert_eq!(
            cfg!(all(debug_assertions, any(unix, not(unix)))),
            guess("true")
        );
    }
}
