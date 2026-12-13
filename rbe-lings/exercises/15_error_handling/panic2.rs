// Practises: the `unwind` and `abort` panic strategies: `cfg!(panic = ...)` and catching an
// unwinding panic with `std::panic::catch_unwind`.
// RBE: Error handling → abort & unwind

use std::any::Any;
use std::panic;

fn risky(n: i32) -> i32 {
    if n < 0 {
        panic!("negative input: {n}");
    }
    n * 2
}

// Turns a panic payload into its message. You don't need to change this.
fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = payload.downcast_ref::<&str>() {
        s.to_string()
    } else {
        "unknown panic".to_string()
    }
}

fn strategy() -> &'static str {
    // TODO: return "unwind" or "abort", depending on how this program was compiled.
    // Use `cfg!(panic = "unwind")`, like the page does.
    todo!()
}

fn try_risky(n: i32) -> Result<i32, String> {
    // TODO: call `risky(n)` inside `panic::catch_unwind(|| ...)`. It returns `Ok(value)` if the
    // closure finished, or `Err(payload)` if it panicked: turn the payload into
    // `Err(panic_message(payload))`.
    todo!()
}

fn main() {
    println!("panic strategy: {}", strategy());
    println!("{:?}", try_risky(21));
    // The default panic hook still prints the message to stderr before `catch_unwind` returns.
    println!("{:?}", try_risky(-1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_unwind() {
        assert_eq!(strategy(), "unwind");
    }

    #[test]
    fn ok_value() {
        assert_eq!(try_risky(21), Ok(42));
    }

    #[test]
    fn caught_panic() {
        assert_eq!(try_risky(-1), Err("negative input: -1".to_string()));
    }
}
