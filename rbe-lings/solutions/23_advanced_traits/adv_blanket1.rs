use std::fmt::{self, Display};

trait StrExt {
    fn initials(&self) -> String;
    fn squash(&self) -> String;
}

trait Stats {
    fn mean(&self) -> Option<f64>;
    fn max_f64(&self) -> Option<f64>;
}

// `str` is a foreign type, but `StrExt` is ours, so the orphan rule allows this impl.
impl StrExt for str {
    fn initials(&self) -> String {
        self.split_whitespace()
            .filter_map(|word| word.chars().next())
            .flat_map(char::to_uppercase)
            .collect()
    }

    fn squash(&self) -> String {
        self.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

// One impl for every element type that converts losslessly to `f64` (`u64` and `i64` don't,
// so they're not covered: `Into<f64>` only exists where no precision is lost).
impl<T: Copy + Into<f64>> Stats for [T] {
    fn mean(&self) -> Option<f64> {
        if self.is_empty() {
            return None;
        }
        let total: f64 = self.iter().map(|&x| x.into()).sum();
        Some(total / self.len() as f64)
    }

    fn max_f64(&self) -> Option<f64> {
        self.iter().map(|&x| x.into()).reduce(f64::max)
    }
}

trait Label {
    fn label(&self) -> String;
}

impl<T: Display + ?Sized> Label for T {
    fn label(&self) -> String {
        format!("[{self}]")
    }
}

struct Point {
    x: i32,
    y: i32,
}

// With `Display`, `Point` falls under the blanket impl: one impl per (trait, type), as
// coherence requires.
impl Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    println!("{}", "grace brewster hopper".initials());
    println!("{:?}", [2u8, 4, 9].mean());
    println!("{} {}", Point { x: 1, y: 2 }.label(), 3.5.label());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings() {
        assert_eq!("ada lovelace".initials(), "AL");
        assert_eq!("  alan  mathison turing ".initials(), "AMT");
        assert_eq!("".initials(), "");
        assert_eq!("a  b \t c\n".squash(), "a b c");
        // Works on `String` too, through deref to `str`.
        assert_eq!(String::from(" x ").squash(), "x");
    }

    #[test]
    fn stats() {
        assert_eq!([1u8, 2, 3, 6].mean(), Some(3.0));
        assert_eq!([-1i32, 1].mean(), Some(0.0));
        assert_eq!([0.5f32, 2.0].max_f64(), Some(2.0));
        assert_eq!(Vec::<u16>::new().mean(), None);
        assert_eq!(<[i32]>::max_f64(&[]), None);
        let v: Vec<u32> = (1..=2).map(|x| x * 10).collect();
        assert_eq!(v.mean(), Some(15.0));
    }

    #[test]
    fn labels() {
        assert_eq!(Point { x: -1, y: 2 }.label(), "[(-1, 2)]");
        assert_eq!("hi".label(), "[hi]");
        assert_eq!(7.label(), "[7]");
    }
}
