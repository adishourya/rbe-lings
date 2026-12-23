// Rules that a password must meet. New rules should be easy to add.
//
// TODO:
// - the trait `Rule`, with `check(&self, password: &str) -> bool` and `message(&self) -> String`
// - `MinLength(usize)`: "needs at least 8 characters"
// - `Contains { what: String, wanted: fn(char) -> bool }`: at least one letter for which `wanted`
//   says true. "needs a digit", if `what` is "a digit". (`fn(char) -> bool` is the type of a plain
//   function.)
// - `problems(rules, password)`: the messages of all rules that aren't met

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
