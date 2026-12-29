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
        // `self` is this module (`my`), `super` its parent (the crate root here), and `crate`
        // the root no matter how deep you are. `crate::` keeps working if `my` moves.
        [
            self::function(),
            self::cool::function(),
            super::function(),
            crate::cool::function(),
        ]
    }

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
        // Paths resolve from the module they're written in, so inside `my`, `cool` is `my::cool`.
        assert_eq!(my::plain(), "my::cool::function");
    }
}
