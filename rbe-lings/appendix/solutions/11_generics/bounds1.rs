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

impl HasArea for Triangle {
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }
}

// The bound is a promise checked at every call site: `total_area` accepts exactly the types that
// implement `HasArea`, and in return its body may call `area`.
fn total_area<T: HasArea>(shapes: &[T]) -> f64 {
    let mut total = 0.0;
    for s in shapes {
        total += s.area();
    }
    total
}

fn show<T: Debug>(t: &T) -> String {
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
