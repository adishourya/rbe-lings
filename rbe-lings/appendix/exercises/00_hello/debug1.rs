// Practises: `#[derive(Debug)]`, `{:?}` and pretty-printing with `{:#?}`.
// RBE: Formatted print → Debug

// TODO: make `{:?}` work for `Person`.
struct Person<'a> {
    name: &'a str,
    age: u8,
}

fn main() {
    let peter = Person {
        name: "Peter",
        age: 27,
    };
    println!("{peter:#?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output() {
        let p = Person {
            name: "Peter",
            age: 27,
        };
        assert_eq!(format!("{p:?}"), r#"Person { name: "Peter", age: 27 }"#);
    }

    #[test]
    fn pretty_debug_output() {
        let p = Person {
            name: "Peter",
            age: 27,
        };
        assert_eq!(
            format!("{p:#?}"),
            "Person {\n    name: \"Peter\",\n    age: 27,\n}"
        );
    }
}
