// Practises: combining conditions with `all(...)`, `any(...)` and `not(...)`, and the `test`
// condition, set only while compiling for `cargo test`.
// RBE: Attributes → cfg → Custom
//
// Custom conditions like `#[cfg(some_condition)]` are switched on from outside, with
// `rustc --cfg some_condition` (or `RUSTFLAGS="--cfg some_condition" cargo build`). Cargo also
// wants custom names declared, under `[lints.rust] unexpected_cfgs` in Cargo.toml. This course
// can't pass compiler flags, so this exercise uses conditions that are already set for you:
// `test` (on under `cargo test`) and `debug_assertions` (on in debug builds, which `cargo test`
// uses).

#[cfg(test)]
fn mode() -> &'static str {
    "test"
}

#[cfg(not(test))]
fn mode() -> &'static str {
    "normal"
}

// TODO: write `greeting` twice: under `cfg(test)` it returns "hello from a test build", in every
// other build it returns "hello".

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

    // TODO: these tests run under `cargo test`. Predict each value, then replace the "?"s.
    #[test]
    fn predictions() {
        assert_eq!(mode(), "?");
        assert_eq!(cfg!(any(test, windows)), guess("?"));
        assert_eq!(cfg!(all(test, not(debug_assertions))), guess("?"));
        assert_eq!(cfg!(not(any(test, debug_assertions))), guess("?"));
        assert_eq!(
            cfg!(all(debug_assertions, any(unix, not(unix)))),
            guess("?")
        );
    }
}
