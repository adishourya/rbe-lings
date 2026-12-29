// Practises: `Display` gives you `to_string()`; `FromStr` gives you `parse()`; the turbofish.
// RBE: Conversion → To and from Strings

use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// TODO: implement `fmt::Display` for `Point` so that `Point { x: 3, y: -4 }.to_string()`
// is "(3, -4)". Don't implement `ToString` yourself.

impl FromStr for Point {
    type Err = String;

    // Parses "3,-4" (spaces around the numbers are allowed).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // `split_once` returns `Some((before, after))`, or `None` if there is no comma.
        let (x, y) = match s.split_once(',') {
            Some(parts) => parts,
            None => return Err(format!("no comma in {s:?}")),
        };
        // TODO: parse `x` and `y` (trimmed) into i32s. If either fails, return
        // Err(format!("bad number in {s:?}")). Matching on a tuple of both results works well.
        todo!()
    }
}

fn sum(a: &str, b: &str) -> i64 {
    // TODO: parse both with the turbofish, `.parse::<i64>()`, unwrap, and add them.
    todo!()
}

fn main() {
    let p: Point = " 1, 2 ".parse().unwrap();
    println!("{p} {}", sum("40", "2"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_string() {
        assert_eq!(Point { x: 3, y: -4 }.to_string(), "(3, -4)");
    }

    #[test]
    fn parse() {
        assert_eq!("3,-4".parse::<Point>(), Ok(Point { x: 3, y: -4 }));
        assert_eq!(" 10 , 20 ".parse(), Ok(Point { x: 10, y: 20 }));
        assert_eq!(
            "3;4".parse::<Point>(),
            Err("no comma in \"3;4\"".to_string())
        );
        assert_eq!(
            "3,four".parse::<Point>(),
            Err("bad number in \"3,four\"".to_string())
        );
    }

    #[test]
    fn round_trip() {
        let p = Point { x: -7, y: 8 };
        let text = p.to_string();
        let back: Point = text.trim_matches(|c| c == '(' || c == ')').parse().unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn turbofish() {
        assert_eq!(sum("40", "2"), 42);
    }
}
