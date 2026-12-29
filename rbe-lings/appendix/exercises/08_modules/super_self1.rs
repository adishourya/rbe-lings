// Practises: relative paths with `self::` and `super::`, and absolute paths with `crate::`.
// RBE: Modules → super and self

fn function() -> &'static str {
    "function"
}

mod cool {
    pub fn function() -> &'static str {
        "cool::function"
    }
}

mod my {
    fn function() -> &'static str {
        "my::function"
    }

    mod cool {
        pub fn function() -> &'static str {
            "my::cool::function"
        }
    }

    pub fn indirect_call() -> [&'static str; 4] {
        // TODO: replace each `todo!()` with a call to the function in the comment. Write the
        // paths explicitly: start each one with `self::`, `super::` or `crate::`.
        [
            todo!(), // my::function
            todo!(), // my::cool::function
            todo!(), // the crate root's function
            todo!(), // the crate root's cool::function
        ]
    }

    // A path with no prefix is relative to the current module, like `self::`.
    pub fn plain() -> &'static str {
        cool::function()
    }
}

fn main() {
    println!("{:?}", my::indirect_call());
    println!("{}", my::plain());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(
            my::indirect_call(),
            [
                "my::function",
                "my::cool::function",
                "function",
                "cool::function"
            ]
        );
    }

    #[test]
    fn plain_path() {
        // TODO: predict which function `my::plain` calls, and replace the "?".
        assert_eq!(my::plain(), "?");
    }
}
