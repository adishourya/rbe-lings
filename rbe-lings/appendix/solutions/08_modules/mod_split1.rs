// ===== split.rs =====
// In split.rs this would be just `mod my;`, and rustc would read my.rs.

fn function() -> &'static str {
    "called `function()`"
}

fn main() {
    println!("{}", my::function());
    println!("{}", function());
    println!("{}", my::indirect_access());
    println!("{}", my::nested::function());
}

mod my {
    // ===== my.rs =====
    // In my.rs these two blocks would be `mod inaccessible;` and `pub mod nested;`, and rustc
    // would read my/inaccessible.rs and my/nested.rs. The file path follows the module path.

    pub fn function() -> &'static str {
        "called `my::function()`"
    }

    fn private_function() -> &'static str {
        "called `my::private_function()`"
    }

    pub fn indirect_access() -> String {
        format!(
            "called `my::indirect_access()`, that\n> {}\n> {}",
            private_function(),
            inaccessible::public_function()
        )
    }

    // ===== my/nested.rs =====
    pub mod nested {
        pub fn function() -> &'static str {
            "called `my::nested::function()`"
        }
    }

    // ===== my/inaccessible.rs =====
    // The module is private, so `public_function` is reachable only from inside `my`: `pub` on
    // an item can't make it more visible than the module that holds it.
    mod inaccessible {
        pub fn public_function() -> &'static str {
            "called `my::inaccessible::public_function()`"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree() {
        assert_eq!(function(), "called `function()`");
        assert_eq!(my::function(), "called `my::function()`");
        assert_eq!(my::nested::function(), "called `my::nested::function()`");
        assert_eq!(
            my::indirect_access(),
            "called `my::indirect_access()`, that\n\
             > called `my::private_function()`\n\
             > called `my::inaccessible::public_function()`"
        );
    }
}
