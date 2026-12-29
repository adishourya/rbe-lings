// Practises: defining a `macro_rules!` macro with no arguments, and where macros can be used.
// RBE: macro_rules!

// A `macro_rules!` macro is only visible *after* its definition in the file, unlike functions,
// which can be used anywhere in their module. So macros go at the top.
macro_rules! answer {
    () => {
        42
    };
}

// The expansion can be any expression; the caller gets a fresh copy each time.
macro_rules! greeting {
    () => {
        String::from("Hello!")
    };
}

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
