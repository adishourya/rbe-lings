// Practises: lifetime elision: the rules that let you leave lifetimes out, and the cases they
// can't decide (or decide differently from what you meant).
// RBE: Scoping rules → Lifetimes → Elision
//
// The rules, roughly:
//   1. each elided input reference gets its own lifetime;
//   2. if there is exactly one input lifetime, outputs get it;
//   3. in a method with `&self` or `&mut self`, outputs get `self`'s lifetime.
//
// TODO: two of the functions below don't compile. Add explicit lifetimes to those two only (the
// other signatures are fine as they are). For each one, work out which rule applied, or why none did.

// Rule 2: one input, so the output borrows from `s`.
fn trim_dots(s: &str) -> &str {
    s.trim_matches('.')
}

// (A)
fn first_nonempty(a: &str, b: &str) -> &str {
    if !a.is_empty() { a } else { b }
}

struct Config {
    name: String,
}

impl Config {
    // Rule 3: the output borrows from `self`.
    fn name(&self) -> &str {
        &self.name
    }

    // (B) Rule 3 applies here too, and ties the output to `self`. But this can also return
    // `fallback`, which has a different, unrelated lifetime.
    fn name_or(&self, fallback: &str) -> &str {
        if self.name.is_empty() {
            fallback
        } else {
            &self.name
        }
    }
}

fn main() {
    let c = Config {
        name: String::new(),
    };
    println!(
        "{} {} {}",
        trim_dots("..hi.."),
        first_nonempty("", "second"),
        c.name_or("anonymous")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn functions() {
        assert_eq!(trim_dots("..x.."), "x");
        assert_eq!(first_nonempty("a", "b"), "a");
        assert_eq!(first_nonempty("", "b"), "b");
    }

    #[test]
    fn methods() {
        let named = Config {
            name: String::from("ferris"),
        };
        let unnamed = Config {
            name: String::new(),
        };
        assert_eq!(named.name(), "ferris");
        assert_eq!(named.name_or("anonymous"), "ferris");
        assert_eq!(unnamed.name_or("anonymous"), "anonymous");
    }
}
