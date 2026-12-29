// Practises: several bounds on one type with `+`; separate bounds for separate type parameters.
// RBE: Generics → Multiple bounds

use std::fmt::{self, Debug, Display};

struct Celsius(f64);

impl Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}°C", self.0)
    }
}

// TODO (1): `both` prints `t` with `{}` and with `{:?}`. Give `T` both bounds, joined with `+`.
fn both<T: Display>(t: &T) -> String {
    format!("{t} / {t:?}")
}

// TODO (2): `pair` should accept two *different* types (see the test). Give it a second type
// parameter `U`, and give each its own `Debug` bound.
fn pair<T>(t: &T, u: &T) -> String {
    format!("({t:?}, {u:?})")
}

// TODO (3): once `both` has both bounds, `both(&Celsius(21.5))` stops compiling. Why? Fix
// `Celsius` (not `both`) so the test passes.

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
