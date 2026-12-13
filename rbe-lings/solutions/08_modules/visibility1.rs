mod my_mod {
    fn private_function() -> &'static str {
        "my_mod::private_function"
    }

    pub fn function() -> &'static str {
        "my_mod::function"
    }

    // Public items can call private ones from the same module.
    pub fn indirect_access() -> String {
        format!("indirect -> {}", private_function())
    }

    // `nested` and its `function` must be visible from the crate root, so both need `pub`.
    pub mod nested {
        pub fn function() -> &'static str {
            "my_mod::nested::function"
        }

        // Visible only in the parent module, `my_mod`, and its descendants.
        pub(super) fn public_in_super_mod() -> &'static str {
            "my_mod::nested::public_in_super_mod"
        }

        // The same, spelled as a path.
        pub(in crate::my_mod) fn public_in_my_mod() -> &'static str {
            "my_mod::nested::public_in_my_mod"
        }
    }

    pub fn call_nested() -> String {
        format!(
            "{} + {}",
            nested::public_in_super_mod(),
            nested::public_in_my_mod()
        )
    }

    // `pub(crate)`: public inside this crate, invisible to any crate that depends on it.
    pub(crate) fn public_function_in_crate() -> &'static str {
        "my_mod::public_function_in_crate"
    }
}

fn main() {
    println!("{}", my_mod::function());
    println!("{}", my_mod::indirect_access());
    println!("{}", my_mod::nested::function());
    println!("{}", my_mod::call_nested());
    println!("{}", my_mod::public_function_in_crate());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachable() {
        assert_eq!(my_mod::function(), "my_mod::function");
        assert_eq!(
            my_mod::indirect_access(),
            "indirect -> my_mod::private_function"
        );
        assert_eq!(my_mod::nested::function(), "my_mod::nested::function");
        assert_eq!(
            my_mod::call_nested(),
            "my_mod::nested::public_in_super_mod + my_mod::nested::public_in_my_mod"
        );
        assert_eq!(
            my_mod::public_function_in_crate(),
            "my_mod::public_function_in_crate"
        );
    }
}
