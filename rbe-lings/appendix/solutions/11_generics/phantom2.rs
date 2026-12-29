use std::marker::PhantomData;
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
enum Inch {}
#[derive(Debug, Clone, Copy)]
enum Mm {}

const MM_PER_INCH: f64 = 25.4;

#[derive(Debug, Clone, Copy)]
struct Length<Unit>(f64, PhantomData<Unit>);

fn inches(n: f64) -> Length<Inch> {
    Length(n, PhantomData)
}

fn mm(n: f64) -> Length<Mm> {
    Length(n, PhantomData)
}

// `Add` without a parameter means `Add<Self>`: the right-hand side must be the same
// `Length<Unit>`, which is exactly what rules out inches + millimetres.
impl<Unit> Add for Length<Unit> {
    type Output = Length<Unit>;

    fn add(self, rhs: Length<Unit>) -> Length<Unit> {
        Length(self.0 + rhs.0, PhantomData)
    }
}

// Conversions live in impls for one concrete unit, so only they can change the marker.
impl Length<Inch> {
    fn to_mm(self) -> Length<Mm> {
        mm(self.0 * MM_PER_INCH)
    }
}

impl Length<Mm> {
    fn to_inches(self) -> Length<Inch> {
        inches(self.0 / MM_PER_INCH)
    }
}

fn main() {
    let foot = inches(12.0);
    let two_feet = foot + foot;
    println!("two feet = {} in = {} mm", two_feet.0, two_feet.to_mm().0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn same_unit() {
        assert!(close((inches(12.0) + inches(12.0)).0, 24.0));
        assert!(close((mm(1.5) + mm(2.5) + mm(6.0)).0, 10.0));
    }

    #[test]
    fn convert_then_add() {
        assert!(close((inches(1.0).to_mm() + mm(4.6)).0, 30.0));
        assert!(close((mm(254.0).to_inches() + inches(2.0)).0, 12.0));
    }
}
