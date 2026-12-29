use std::fmt::{self, Debug, Display};

// `Debug` comes from a derive; `Display` has to be written by hand. `both` needs both.
#[derive(Debug)]
struct Celsius(f64);

impl Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}°C", self.0)
    }
}

// `+` joins bounds on the same type parameter.
fn both<T: Debug + Display>(t: &T) -> String {
    format!("{t} / {t:?}")
}

// `,` separates type parameters; with one `T`, both arguments would have to be the same type.
fn pair<T: Debug, U: Debug>(t: &T, u: &U) -> String {
    format!("({t:?}, {u:?})")
}

fn main() {
    println!("{}", both(&"words"));
    println!("{}", pair(&[1, 2], &vec!['a']));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_debug() {
        assert_eq!(both(&"hi"), "hi / \"hi\"");
        assert_eq!(both(&3), "3 / 3");
        assert_eq!(both(&Celsius(21.5)), "21.5°C / Celsius(21.5)");
    }

    #[test]
    fn two_types() {
        assert_eq!(pair(&[1, 2], &vec!['a']), "([1, 2], ['a'])");
        assert_eq!(pair(&true, &"no"), "(true, \"no\")");
    }
}
