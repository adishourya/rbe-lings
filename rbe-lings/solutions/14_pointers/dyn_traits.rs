trait Rule {
    fn check(&self, password: &str) -> bool;
    fn message(&self) -> String;
}

struct MinLength(usize);

struct Contains {
    what: String,
    wanted: fn(char) -> bool,
}

impl Rule for MinLength {
    fn check(&self, password: &str) -> bool {
        password.chars().count() >= self.0
    }

    fn message(&self) -> String {
        format!("needs at least {} characters", self.0)
    }
}

impl Rule for Contains {
    fn check(&self, password: &str) -> bool {
        password.chars().any(self.wanted)
    }

    fn message(&self) -> String {
        format!("needs {}", self.what)
    }
}

fn problems(rules: &[Box<dyn Rule>], password: &str) -> Vec<String> {
    rules
        .iter()
        .filter(|rule| !rule.check(password))
        .map(|rule| rule.message())
        .collect()
}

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
