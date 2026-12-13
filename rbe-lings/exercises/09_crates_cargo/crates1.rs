// Practises: a library crate's public API: only `pub` items can be used by the crates that link
// it, and `pub use` re-exports let a library offer short paths to deeply nested items.
// RBE: Crates → Creating a Library, Using a Library
//
// Pretend the `rary` module is the library from the book, compiled on its own with
// `rustc --crate-type=lib rary.rs`, and that everything after it is `executable.rs`, linked
// with `rustc executable.rs --extern rary=library.rlib`. The executable then sees `rary` as a
// module named after the library, and only its `pub` items. A sibling module sees exactly the
// same, so `mod rary` behaves like the real thing here.

// ===== rary.rs (the library) =====
mod rary {
    pub fn public_function() -> String {
        "called rary's `public_function()`".to_string()
    }

    fn private_function() -> String {
        "called rary's `private_function()`".to_string()
    }

    pub fn indirect_access() -> String {
        format!(
            "called rary's `indirect_access()`, that\n> {}",
            private_function()
        )
    }

    pub mod shapes {
        pub mod circle {
            pub fn area(radius: f64) -> f64 {
                std::f64::consts::PI * radius * radius
            }
        }
    }

    // TODO: users of the library shouldn't have to know about `shapes::circle`. Re-export
    // `area` at the top of the library with `pub use`, so `rary::area` works.
}

// ===== executable.rs =====
fn run() -> Vec<String> {
    vec![
        rary::public_function(),
        // TODO: `private_function` isn't part of the library's API. Reach it the way the
        // library allows: through `indirect_access`.
        rary::private_function(),
        format!("{:.2}", rary::area(1.0)),
    ]
}

fn main() {
    for line in run() {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_api() {
        assert_eq!(
            run(),
            [
                "called rary's `public_function()`",
                "called rary's `indirect_access()`, that\n> called rary's `private_function()`",
                "3.14",
            ]
        );
    }

    #[test]
    fn both_paths() {
        // A re-export is another name for the same function, not a copy.
        assert_eq!(rary::area(2.0), rary::shapes::circle::area(2.0));
    }
}
