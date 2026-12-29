// GOAL
//   Practise extension traits (adding methods to `str` and slices you don't own), blanket impls
//   (`impl<T: ...> Trait for T`), and the "conflicting implementations" error (E0119) that
//   coherence raises when two impls could apply to the same type.
//
// DO
//   1. Implement `StrExt` for `str`. `initials("ada lovelace")` is "AL"; `squash("a  b \t c")`
//      collapses every run of whitespace into one space: "a b c".
//   2. Implement `Stats` for every slice `[T]` whose elements are `Copy + Into<f64>` (one blanket
//      impl covers `[u8]`, `[i32]`, `[f32]`, ...). The mean of an empty slice is `None`.
//   3. `Label` has a blanket impl for every `Display` type, and a second impl for `Point`. That's
//      E0119. Keep the blanket impl, delete the `Point` impl, and give `Point` the `Display` impl
//      it needs so that it still gets the label "(x, y)".
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   GBH
//   Some(5.0)
//   [(1, 2)] [3.5]
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt::{self, Display};

trait StrExt {
    fn initials(&self) -> String;
    fn squash(&self) -> String;
}

trait Stats {
    fn mean(&self) -> Option<f64>;
    fn max_f64(&self) -> Option<f64>;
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

impl Label for Point {
    fn label(&self) -> String {
        format!("[({}, {})]", self.x, self.y)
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
