// Practises: Cargo's project layout conventions: which files become binaries, and what they're
// called.
// RBE: Cargo → Conventions
//
// Cargo finds targets by where files are, with no configuration:
//   src/main.rs            -> a binary named after the package
//   src/bin/<name>.rs      -> a binary called <name>
//   src/bin/<name>/main.rs -> a binary called <name> (for a binary with its own modules)
//   src/lib.rs             -> the library, not a binary
// Anything else (other files in src/, tests/, examples/, benches/) is not a binary target.
//
// This course works the same way: every exercise is a binary, listed in Cargo.toml, and the
// runner builds just one of them with `cargo run --bin <name>`. Cargo tells each binary its
// own name through `env!("CARGO_BIN_NAME")`.

// TODO: return the name of the binary that `path` defines, or `None` if it defines no binary.
// `strip_prefix` and `strip_suffix` return `Option<&str>`: `Some(rest)` when the text starts
// (or ends) with the pattern. `contains('/')` tells you whether a name has a directory in it.
fn binary_name(path: &str, package: &str) -> Option<String> {
    todo!()
}

// TODO: return this binary's name, as Cargo passed it to the compiler.
fn this_binary() -> &'static str {
    todo!()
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
