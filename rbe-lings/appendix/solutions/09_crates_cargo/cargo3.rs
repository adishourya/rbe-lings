pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("divide by zero");
    }
    a / b
}

// Private: no other crate can call it, but a child module can, so it can still be unit tested.
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    println!("{} {}", divide(10, 2), is_even(4));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn divides() {
        assert_eq!(divide(10, 2), 5);
        assert_eq!(divide(-9, 3), -3);
    }

    // `expected` matches part of the panic message, so an unrelated panic still fails the test.
    #[test]
    #[should_panic(expected = "divide by zero")]
    fn divide_by_zero() {
        divide(1, 0);
    }

    // `use super::*` brought the private `is_even` in: privacy stops at the module's
    // descendants, and `tests` is one.
    #[test]
    fn private_is_even() {
        assert!(is_even(4));
        assert!(!is_even(7));
    }

    #[test]
    #[ignore = "needs a database server"]
    fn needs_database() {
        panic!("no database server at localhost:5432");
    }

    // Tests run at the same time, on several threads. If two tests wrote to the same file, their
    // writes would interleave. Each test gets its own file name.
    // The process id keeps two simultaneous `cargo test` runs apart; the tag keeps the tests
    // within one run apart.
    fn scratch_path(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("rbe-cargo3-{}-{tag}.txt", std::process::id()))
    }

    fn write_five_times(tag: &str, word: &str) -> String {
        let path = scratch_path(tag);
        fs::write(&path, format!("{word}\n").repeat(5)).unwrap();
        let contents = fs::read_to_string(&path).unwrap();
        fs::remove_file(&path).unwrap();
        contents
    }

    #[test]
    fn writes_ferris() {
        assert_eq!(write_five_times("ferris", "Ferris"), "Ferris\n".repeat(5));
    }

    #[test]
    fn writes_corro() {
        assert_eq!(write_five_times("corro", "Corro"), "Corro\n".repeat(5));
    }

    #[test]
    fn distinct_paths() {
        assert_ne!(scratch_path("a"), scratch_path("b"));
        assert!(scratch_path("a").starts_with(std::env::temp_dir()));
    }
}
