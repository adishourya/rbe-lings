// `env!` expands to a string literal at compile time, so the binary carries its own name and
// version without reading Cargo.toml at run time.
fn banner() -> String {
    format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

fn parse_version(version: &str) -> (u32, u32, u32) {
    // `split` is lazy: each `next()` pulls one more piece. Panicking on bad input is fine for a
    // version that Cargo itself has already validated.
    let mut parts = version.split('.');
    let mut next = || parts.next().unwrap().parse().unwrap();
    (next(), next(), next())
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
