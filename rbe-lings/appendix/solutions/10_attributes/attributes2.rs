// With Cargo, the crate's type comes from where the file is (src/main.rs, src/lib.rs,
// src/bin/) and its name from Cargo.toml, so the attributes are gone.

fn crate_name() -> &'static str {
    env!("CARGO_CRATE_NAME")
}

fn main() {
    println!("this crate is called `{}`", crate_name());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_matches_module_path() {
        // `module_path!()` is the path of the current module, starting with the crate's name.
        assert_eq!(module_path!(), format!("{}::tests", crate_name()));
    }
}
