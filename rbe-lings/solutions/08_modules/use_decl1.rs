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

use deeply::nested::{my_first_function, my_second_function};

fn both() -> (&'static str, &'static str) {
    (my_first_function(), my_second_function())
}

// Two items can't share a name in one scope; `as` picks a local name for the import.
use deeply::nested::function as other_function;

fn renamed() -> &'static str {
    other_function()
}

fn shadowed() -> (&'static str, &'static str, &'static str) {
    let before = function();
    let inside = {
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
        // A `use` inside a block is scoped like a `let`: once the block ends, `function` means
        // the crate-root function again.
        assert_eq!(
            shadowed(),
            ("function", "deeply::nested::function", "function")
        );
    }
}
