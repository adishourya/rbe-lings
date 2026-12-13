fn binary_name(path: &str, package: &str) -> Option<String> {
    if path == "src/main.rs" {
        return Some(package.to_string());
    }
    // `?` on an `Option` returns `None` from the function right away: not under src/bin/,
    // not a binary.
    let rest = path.strip_prefix("src/bin/")?;
    // `or_else` runs its closure only when the first strip found nothing.
    match rest
        .strip_suffix("/main.rs")
        .or_else(|| rest.strip_suffix(".rs"))
    {
        // src/bin/server/db.rs is a module of the `server` binary, not a binary of its own.
        Some(name) if !name.contains('/') => Some(name.to_string()),
        _ => None,
    }
}

fn this_binary() -> &'static str {
    env!("CARGO_BIN_NAME")
}

fn main() {
    println!("I am `{}`", this_binary());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_rs() {
        assert_eq!(binary_name("src/main.rs", "foo"), Some("foo".to_string()));
    }

    #[test]
    fn bin_dir() {
        assert_eq!(
            binary_name("src/bin/my_other_bin.rs", "foo"),
            Some("my_other_bin".to_string())
        );
        assert_eq!(
            binary_name("src/bin/server/main.rs", "foo"),
            Some("server".to_string())
        );
    }

    #[test]
    fn not_binaries() {
        for path in [
            "src/lib.rs",
            "src/utils.rs",
            "src/bin/server/db.rs",
            "tests/my_test.rs",
            "examples/demo.rs",
            "Cargo.toml",
        ] {
            assert_eq!(binary_name(path, "foo"), None, "{path}");
        }
    }

    #[test]
    fn knows_its_name() {
        // This file is built as `cargo2` (and its solution as `cargo2_sol`).
        assert!(this_binary().starts_with("cargo2"), "{}", this_binary());
    }
}
