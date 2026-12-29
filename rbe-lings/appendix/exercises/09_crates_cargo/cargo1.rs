// Practises: the `[package]` section of Cargo.toml (name, version) and reading it at compile
// time: Cargo passes it to rustc as environment variables, and `env!` turns them into `&str`s.
// RBE: Cargo → Dependencies
//
// Cargo sets, among others: CARGO_PKG_NAME, CARGO_PKG_VERSION, CARGO_PKG_VERSION_MAJOR,
// CARGO_PKG_VERSION_MINOR and CARGO_PKG_VERSION_PATCH. `env!("NAME")` reads one while
// compiling (it is a compile error if the variable is missing).
// The tests can't know this package's name or version, so they compare against `env!` too.

// TODO: return "<name> v<version>", e.g. "foo v0.1.0", built from the package's name and version.
fn banner() -> String {
    todo!()
}

// TODO: split a version like "1.20.3" into its three numbers.
// `split('.')` gives the pieces; `.parse().unwrap()` turns each into a `u32`.
fn parse_version(version: &str) -> (u32, u32, u32) {
    todo!()
}

fn main() {
    println!("{}", banner());
    println!("{:?}", parse_version(env!("CARGO_PKG_VERSION")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_uses_package_metadata() {
        let expected = format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        assert_eq!(banner(), expected);
    }

    #[test]
    fn parses() {
        assert_eq!(parse_version("1.20.3"), (1, 20, 3));
        assert_eq!(parse_version("0.1.0"), (0, 1, 0));
    }

    #[test]
    fn agrees_with_cargo() {
        let major = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap();
        let minor = env!("CARGO_PKG_VERSION_MINOR").parse().unwrap();
        let patch = env!("CARGO_PKG_VERSION_PATCH").parse().unwrap();
        assert_eq!(
            parse_version(env!("CARGO_PKG_VERSION")),
            (major, minor, patch)
        );
    }
}
