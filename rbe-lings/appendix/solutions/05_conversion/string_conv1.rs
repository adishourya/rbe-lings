use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// `Display` is the one to implement: the blanket `impl<T: Display> ToString for T` then gives
// `to_string()`, and `{}` in `println!` works too.
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = match s.split_once(',') {
            Some(parts) => parts,
            None => return Err(format!("no comma in {s:?}")),
        };
        // The field types tell both `parse` calls to produce i32s.
        match (x.trim().parse(), y.trim().parse()) {
            (Ok(x), Ok(y)) => Ok(Point { x, y }),
            _ => Err(format!("bad number in {s:?}")),
        }
    }
}

fn sum(a: &str, b: &str) -> i64 {
    a.parse::<i64>().unwrap() + b.parse::<i64>().unwrap()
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
