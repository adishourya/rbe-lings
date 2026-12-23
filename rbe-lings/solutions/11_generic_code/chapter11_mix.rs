use std::fmt::{self, Display};

struct Ranking<T> {
    items: Vec<(T, i32)>,
}

impl<T> Ranking<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    fn best(&self) -> Option<&T> {
        let mut best = self.items.first()?;
        for pair in &self.items {
            if pair.1 > best.1 {
                best = pair;
            }
        }
        Some(&best.0)
    }
}

impl<T: PartialEq> Ranking<T> {
    fn add(&mut self, item: T, points: i32) {
        for pair in &mut self.items {
            if pair.0 == item {
                pair.1 += points;
                return;
            }
        }
        self.items.push((item, points));
    }
}

impl<T: Display + PartialEq> Display for Ranking<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let best = self.best();
        for (item, points) in &self.items {
            let star = if Some(item) == best { " *" } else { "" };
            writeln!(f, "{item} ({points}){star}")?;
        }
        Ok(())
    }
}

fn main() {
    let mut drinks = Ranking::new();
    drinks.add("tea", 4);
    drinks.add("milk", 5);
    drinks.add("tea", 3);
    println!("{:?}\n{drinks}", drinks.best());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut r = Ranking::new();
        assert_eq!(r.best(), None);
        r.add("tea", 4);
        r.add("milk", 5);
        r.add("juice", 5);
        assert_eq!(r.best(), Some(&"milk"));
        r.add("tea", 3);
        assert_eq!(r.best(), Some(&"tea"));
        assert_eq!(r.to_string(), "tea (7) *\nmilk (5)\njuice (5)\n");
    }
}
