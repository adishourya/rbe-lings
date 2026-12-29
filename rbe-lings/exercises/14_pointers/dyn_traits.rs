// GOAL
//   Check a password against a list of rules, so that new kinds of rules are easy to add.
//
// DO
//   1. Make a trait `Rule` with two methods: `check(&self, password: &str) -> bool`, true if the
//      password is fine, and `message(&self) -> String`, which says what's missing.
//   2. Make a struct `MinLength(usize)` and implement `Rule` for it: the password has at least
//      that many characters. The message is like "needs at least 8 characters".
//   3. Make a struct `Contains { what: String, wanted: fn(char) -> bool }` and implement `Rule`
//      for it: `wanted` says true for at least one character. The message is "needs " and `what`,
//      like "needs a digit". (`fn(char) -> bool` is the type of a plain function.)
//   4. Write `problems(rules, password)`: it takes a `&[Box<dyn Rule>]` and a `&str`, and gives
//      back a `Vec<String>` with the messages of all rules that aren't met, in order.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   ["needs at least 8 characters", "needs a digit"]
//   []
//
// `rbe` also runs the tests at the bottom of this file.

fn main() {
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(MinLength(8)),
        Box::new(Contains {
            what: String::from("a digit"),
            wanted: |c| c.is_numeric(),
        }),
    ];
    println!("{:?}", problems(&rules, "teapot"));
    println!("{:?}", problems(&rules, "teapot-1905"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        struct NotTeapot; // a rule from "somebody else"
        impl Rule for NotTeapot {
            fn check(&self, password: &str) -> bool {
                password != "teapot"
            }
            fn message(&self) -> String {
                String::from("too obvious")
            }
        }
        let rules: Vec<Box<dyn Rule>> = vec![
            Box::new(MinLength(8)),
            Box::new(Contains {
                what: String::from("a digit"),
                wanted: |c| c.is_numeric(),
            }),
            Box::new(NotTeapot),
        ];
        assert_eq!(
            problems(&rules, "teapot"),
            vec![
                "needs at least 8 characters",
                "needs a digit",
                "too obvious"
            ]
        );
        assert!(problems(&rules, "teapot-1905").is_empty());
    }
}
