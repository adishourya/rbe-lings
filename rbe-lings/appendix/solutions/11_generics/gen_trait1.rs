trait Absorb<T> {
    fn absorb(&mut self, other: T);
}

impl Absorb<&str> for Vec<String> {
    fn absorb(&mut self, other: &str) {
        self.push(other.to_string());
    }
}

impl Absorb<char> for Vec<String> {
    fn absorb(&mut self, other: char) {
        self.push(other.to_string());
    }
}

// `Absorb<&str>`, `Absorb<char>` and `Absorb<Vec<String>>` are three different traits as far as
// the compiler is concerned, so one type can implement all of them.
impl Absorb<Vec<String>> for Vec<String> {
    fn absorb(&mut self, other: Vec<String>) {
        self.extend(other);
    }
}

trait PairWith<T> {
    fn pair_with(self, other: T) -> (Self, T)
    where
        Self: Sized;
}

impl<T, U> PairWith<T> for U {
    fn pair_with(self, other: T) -> (U, T) {
        (self, other)
    }
}

fn main() {
    let mut log: Vec<String> = Vec::new();
    log.absorb("start");
    log.absorb('!');
    println!("{log:?} {:?}", 1.pair_with("one"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absorbs_everything() {
        let mut v: Vec<String> = Vec::new();
        v.absorb("a");
        v.absorb('b');
        v.absorb(vec!["c".to_string(), "d".to_string()]);
        assert_eq!(v, ["a", "b", "c", "d"]);
    }

    #[test]
    fn blanket() {
        assert_eq!('x'.pair_with(2.5), ('x', 2.5));
        assert_eq!("k".pair_with(vec![1]), ("k", vec![1]));
    }
}
