// Practises: `use` to bind a path to a shorter name, importing several items at once, renaming
// with `as`, and `use` inside a block (which shadows outer names only in that block).
// RBE: Modules → The use declaration

mod deeply {
    pub mod nested {
        pub fn my_first_function() -> &'static str {
            "first"
        }

        pub fn my_second_function() -> &'static str {
            "second"
        }

        pub fn function() -> &'static str {
            "deeply::nested::function"
        }
    }
}

fn function() -> &'static str {
    "function"
}

// TODO: bring `my_first_function` and `my_second_function` into scope with a single `use` line
// (braces: `use a::b::{x, y};`).

fn both() -> (&'static str, &'static str) {
    (my_first_function(), my_second_function())
}

// TODO: bring `deeply::nested::function` into scope as `other_function`. Plain `use` would clash
// with the `function` defined at the crate root.

fn renamed() -> &'static str {
    other_function()
}

fn shadowed() -> (&'static str, &'static str, &'static str) {
    let before = function();
    let inside = {
        // This `use` only applies inside this block, and shadows the outer `function`.
        use crate::deeply::nested::function;
        function()
    };
    let after = function();
    (before, inside, after)
}

fn main() {
    println!("{:?} {} {:?}", both(), renamed(), shadowed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports() {
        assert_eq!(both(), ("first", "second"));
        assert_eq!(renamed(), "deeply::nested::function");
    }

    #[test]
    fn shadowing() {
        // TODO: predict the three strings, then replace the "?"s.
        assert_eq!(shadowed(), ("?", "?", "?"));
    }
}
