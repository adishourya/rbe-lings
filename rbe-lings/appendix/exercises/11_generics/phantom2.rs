// Practises: phantom unit types plus a generic `impl Add`: lengths in the same unit add up,
// lengths in different units don't compile, and conversions change the unit explicitly.
// RBE: Generics → Phantom type parameters → Testcase: unit clarification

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

// TODO (1): implement `Add` for `Length<Unit>`, for *every* `Unit` at once: a length plus a length
// of the same unit gives a length of that unit. (The RBE page has the shape of this `impl`.)

impl Length<Inch> {
    fn to_mm(self) -> Length<Mm> {
        // TODO (2)
        todo!()
    }
}

impl Length<Mm> {
    fn to_inches(self) -> Length<Inch> {
        // TODO (3)
        todo!()
    }
}

fn main() {
    let foot = inches(12.0);
    let two_feet = foot + foot;
    println!("two feet = {} in = {} mm", two_feet.0, two_feet.to_mm().0);
    // Try it: `foot + mm(1.0)` is a compile error: mismatched types.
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
