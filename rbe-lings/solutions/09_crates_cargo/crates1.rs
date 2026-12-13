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

    // The module layout is an implementation detail; `pub use` publishes a shorter path to
    // the same item, so the library can reorganise `shapes` later without breaking its users.
    pub use self::shapes::circle::area;
}

// ===== executable.rs =====
fn run() -> Vec<String> {
    vec![
        rary::public_function(),
        // A public function may call private ones in its own crate; that's how a library
        // keeps helpers hidden while still using them.
        rary::indirect_access(),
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
