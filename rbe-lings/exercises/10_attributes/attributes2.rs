// Practises: the crate-level attributes `crate_type` and `crate_name`, and why they don't belong
// in a Cargo project.
// RBE: Attributes → Crates
//
// These two lines come from a file that was built with plain `rustc lib.rs`. There, they make
// the crate a library called `rary`. Under Cargo, Cargo decides the crate's type and name (from
// Cargo.toml) and passes them to rustc as flags. `crate_type` is then silently ignored, and a
// `crate_name` that disagrees with Cargo's is an error.
//
// TODO: make this build under Cargo by removing what Cargo already decides. Then implement
// `crate_name`: Cargo tells the compiler the crate's name in the `CARGO_CRATE_NAME` variable,
// which you can read with `env!`.

#![crate_type = "lib"]
#![crate_name = "rary"]

fn crate_name() -> &'static str {
    todo!()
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
