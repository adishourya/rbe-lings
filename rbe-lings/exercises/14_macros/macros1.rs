// Practises: defining a `macro_rules!` macro with no arguments, and where macros can be used.
// RBE: macro_rules!
//
// TODO: this doesn't compile: `answer!` is used before the compiler has seen it. Functions can
// be defined anywhere in a module, but a `macro_rules!` macro only exists *below* its definition.
// Move the definition up.
//
// TODO: then write a second macro, `greeting!`, that takes no arguments and expands to
// `String::from("Hello!")`.

fn main() {
    println!("{} {}", greeting!(), answer!());
}

#[cfg(test)]
mod tests {
    #[test]
    fn expands() {
        assert_eq!(answer!(), 42);
        assert_eq!(answer!() + 1, 43);
        let mut s: String = greeting!();
        s.push_str(" World");
        assert_eq!(s, "Hello! World");
    }
}

macro_rules! answer {
    () => {
        42
    };
}
