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

// The empty maximum must lose to everything, so it's the smallest `i64` there is.
impl Monoid for Max {
    const EMPTY: Self = Max(i64::MIN);
    fn combine(self, other: Self) -> Self {
        Max(self.0.max(other.0))
    }
}

// `String::new` is a `const fn`, so an empty `String` is a valid constant (it doesn't allocate).
impl Monoid for String {
    const EMPTY: Self = String::new();
    fn combine(mut self, other: Self) -> Self {
        self.push_str(&other);
        self
    }
}

// No value of `M` is needed to get started: the starting point comes from the type.
fn fold_all<M: Monoid>(items: impl IntoIterator<Item = M>) -> M {
    items.into_iter().fold(M::EMPTY, M::combine)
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

    // Go through metres: both factors are compile-time constants of the two types.
    fn convert<V: Unit>(&self) -> Length<V> {
        Length::new(self.value / U::PER_METRE * V::PER_METRE)
    }
}

impl<U: Unit> fmt::Display for Length<U> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Forward the formatter so `{:.2}` applies to the number.
        fmt::Display::fmt(&self.value, f)?;
        write!(f, " {}", U::SYMBOL)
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
