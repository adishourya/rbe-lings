use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq)]
enum Light {
    Red,
    Green,
}

mod shapes {
    pub fn square(x: u32) -> u32 {
        x * x
    }
}

struct Name(String);

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in words {
        map.insert(w.to_string(), w.len());
    }
    map
}

fn next(light: Light) -> Light {
    match light {
        Light::Red => Light::Green,
        Light::Green => Light::Red,
    }
}

fn area() -> u32 {
    shapes::square(4)
}

fn main() {
    println!("{:?}", word_lengths(&["hi", "there"]));
    println!("{:?} {} {}", next(Light::Red), area(), Name("ann".into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        let m = word_lengths(&["hi", "there"]);
        assert_eq!(m["hi"], 2);
        assert_eq!(m["there"], 5);
    }

    #[test]
    fn lights() {
        assert_eq!(next(Light::Red), Light::Green);
        assert_eq!(next(Light::Green), Light::Red);
    }

    #[test]
    fn squares_and_names() {
        assert_eq!(area(), 16);
        assert_eq!(Name("ann".into()).to_string(), "<ann>");
    }
}
