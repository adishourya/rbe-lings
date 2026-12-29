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

// Turns a panic payload into its message. A panic payload can be any type; `panic!` with a
// format string makes a `String`, and with a plain literal a `&str`.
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
    // `cfg!` is evaluated at compile time; `panic = "abort"` is set with `-C panic=abort` or in
    // Cargo.toml's `[profile]`.
    if cfg!(panic = "unwind") {
        "unwind"
    } else {
        "abort"
    }
}

fn try_risky(n: i32) -> Result<i32, String> {
    // `catch_unwind` stops an unwinding panic at this point and hands back its payload. Under
    // `panic = "abort"` there is no unwinding, so the whole process would end instead.
    match panic::catch_unwind(|| risky(n)) {
        Ok(v) => Ok(v),
        Err(payload) => Err(panic_message(payload)),
    }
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
