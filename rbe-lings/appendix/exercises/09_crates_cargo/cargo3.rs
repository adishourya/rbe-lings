// Practises: unit tests in a `#[cfg(test)]` child module, testing private functions,
// `#[should_panic]`, `#[ignore]`, and keeping tests that run concurrently out of each other's way.
// RBE: Cargo → Tests
//
// This time the tests themselves are the exercise. `cargo test` runs every `#[test]` function;
// `cargo test name` runs only those whose name contains `name`; `cargo test -- --ignored` runs
// the ignored ones.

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

    // TODO: dividing by zero is *supposed* to panic. Tell the test harness, and make it check
    // the panic message too, so a panic for some other reason still fails the test.
    #[test]
    fn divide_by_zero() {
        divide(1, 0);
    }

    // TODO: write the test: assert that 4 is even and that 7 isn't.
    #[test]
    fn private_is_even() {
        todo!()
    }

    // TODO: this test needs a server that isn't running here. Keep it, but have `cargo test`
    // skip it unless asked for with `--ignored`.
    #[test]
    fn needs_database() {
        panic!("no database server at localhost:5432");
    }

    // Tests run at the same time, on several threads. If two tests wrote to the same file, their
    // writes would interleave. Each test gets its own file name.
    // TODO: return a path in `std::env::temp_dir()` that includes `tag` and this process's id
    // (`std::process::id()`), e.g. ".../rbe-cargo3-12345-ferris.txt". Different tags must give
    // different paths.
    fn scratch_path(tag: &str) -> PathBuf {
        todo!()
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
