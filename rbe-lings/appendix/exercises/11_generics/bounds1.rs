// Practises: trait bounds (`T: Trait`): they limit which types a generic accepts, and in exchange
// let generic code call the trait's methods.
// RBE: Generics → Bounds

use std::fmt::Debug;

trait HasArea {
    fn area(&self) -> f64;
}

#[derive(Debug)]
struct Rectangle {
    length: f64,
    height: f64,
}

#[derive(Debug)]
struct Triangle {
    base: f64,
    height: f64,
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.length * self.height
    }
}

// TODO (1): implement `HasArea` for `Triangle` (half of base times height).

// TODO (2): "no method named `area` found for reference `&T`". Inside a generic function the
// compiler only lets you use what the bounds promise. Add the bound that promises `area`.
fn total_area<T>(shapes: &[T]) -> f64 {
    let mut total = 0.0;
    for s in shapes {
        total += s.area();
    }
    total
}

// TODO (3): `{:?}` needs `Debug`. Bound `T` here too.
fn show<T>(t: &T) -> String {
    format!("{:?}", t)
}

fn main() {
    let rects = [
        Rectangle {
            length: 3.0,
            height: 4.0,
        },
        Rectangle {
            length: 1.0,
            height: 1.0,
        },
    ];
    println!("{} has area {}", show(&rects[0]), total_area(&rects));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangles() {
        let r = [
            Rectangle {
                length: 3.0,
                height: 4.0,
            },
            Rectangle {
                length: 2.0,
                height: 0.5,
            },
        ];
        assert_eq!(total_area(&r), 13.0);
    }

    #[test]
    fn triangles() {
        let t = [
            Triangle {
                base: 4.0,
                height: 3.0,
            },
            Triangle {
                base: 1.0,
                height: 1.0,
            },
        ];
        assert_eq!(total_area(&t), 6.5);
        assert_eq!(show(&t[1]), "Triangle { base: 1.0, height: 1.0 }");
    }
}
