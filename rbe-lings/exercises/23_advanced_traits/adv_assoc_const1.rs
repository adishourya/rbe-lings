// GOAL
//   Practise associated consts in traits (`const EMPTY: Self;`), read through a generic type
//   parameter (`M::EMPTY`, `U::SYMBOL`) without any value of that type.
//
//   Part 1, a monoid: a type with an "empty" value and a way to combine two values. One generic
//   `fold_all` then works for sums, maxima and strings alike.
//
//   Part 2, units in the type: a `Length<Feet>` stores only an `f64`; the unit's symbol and size
//   come from associated consts.
//
// DO
//   1. Implement `Monoid` for `Max` (what's the empty maximum?) and for `String`.
//   2. Write `fold_all`: start from `M::EMPTY` and combine every item into it.
//   3. Write `Length::convert`, and the `Display` impl (e.g. "3.5 ft").
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Sum(12)
//   100 m = 328.1 ft
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt;
use std::marker::PhantomData;

trait Monoid {
    const EMPTY: Self;
    fn combine(self, other: Self) -> Self;
}

#[derive(Debug, PartialEq)]
struct Sum(i64);

#[derive(Debug, PartialEq)]
struct Max(i64);

impl Monoid for Sum {
    const EMPTY: Self = Sum(0);
    fn combine(self, other: Self) -> Self {
        Sum(self.0 + other.0)
    }
}

fn fold_all<M: Monoid>(items: impl IntoIterator<Item = M>) -> M {
    todo!()
}

trait Unit {
    const SYMBOL: &'static str;
    const PER_METRE: f64; // how many of this unit make one metre
}

struct Metres;
struct Feet;
struct Inches;

impl Unit for Metres {
    const SYMBOL: &'static str = "m";
    const PER_METRE: f64 = 1.0;
}
impl Unit for Feet {
    const SYMBOL: &'static str = "ft";
    const PER_METRE: f64 = 3.28084;
}
impl Unit for Inches {
    const SYMBOL: &'static str = "in";
    const PER_METRE: f64 = 39.3701;
}

struct Length<U: Unit> {
    value: f64,
    unit: PhantomData<U>,
}

impl<U: Unit> Length<U> {
    fn new(value: f64) -> Self {
        Length {
            value,
            unit: PhantomData,
        }
    }

    fn convert<V: Unit>(&self) -> Length<V> {
        todo!()
    }
}

impl<U: Unit> fmt::Display for Length<U> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

fn main() {
    println!("{:?}", fold_all([3, 4, 5].map(Sum)));
    let run = Length::<Metres>::new(100.0);
    println!("{run} = {:.1}", run.convert::<Feet>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds() {
        assert_eq!(fold_all([1, 2, 3].map(Sum)), Sum(6));
        assert_eq!(fold_all(Vec::<Sum>::new()), Sum(0));
        assert_eq!(fold_all([-5, 7, 2].map(Max)), Max(7));
        assert_eq!(fold_all(Vec::<Max>::new()), Max(i64::MIN));
        let words = ["ab", "c", "", "de"].map(String::from);
        assert_eq!(fold_all(words), "abcde");
        assert_eq!(fold_all(Vec::<String>::new()), "");
    }

    #[test]
    fn units() {
        let foot = Length::<Feet>::new(1.0);
        let inches = foot.convert::<Inches>();
        assert!((inches.value - 12.0).abs() < 1e-3);
        let back = inches.convert::<Feet>();
        assert!((back.value - 1.0).abs() < 1e-9);
        assert_eq!(Length::<Metres>::new(2.5).to_string(), "2.5 m");
        assert_eq!(format!("{:.2}", foot.convert::<Metres>()), "0.30 m");
        assert_eq!(Length::<Inches>::new(3.0).to_string(), "3 in");
    }
}
