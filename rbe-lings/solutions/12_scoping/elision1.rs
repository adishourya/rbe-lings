fn trim_dots(s: &str) -> &str {
    s.trim_matches('.')
}

// Two input lifetimes and no `self`: no rule picks one for the output, so we must.
fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str {
    if !a.is_empty() { a } else { b }
}

struct Config {
    name: String,
}

impl Config {
    fn name(&self) -> &str {
        &self.name
    }

    // Rule 3 would have tied the result to `self` alone. Naming one lifetime for `self` and
    // `fallback` says the result may come from either.
    fn name_or<'a>(&'a self, fallback: &'a str) -> &'a str {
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
