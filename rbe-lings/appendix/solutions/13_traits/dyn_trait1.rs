// Practises: returning a trait object `Box<dyn Trait>`, and a collection of trait objects.
// RBE: Traits → Returning Traits with `dyn`

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Circle {
    r: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn name(&self) -> String {
        "circle".to_string()
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn name(&self) -> String {
        "square".to_string()
    }
}

// `Circle` and `Square` have different sizes, so the function can't return "some Shape" by value.
// A `Box` is always pointer-sized; `dyn Shape` says the methods are looked up at run time.
fn parse_shape(kind: &str, size: f64) -> Box<dyn Shape> {
    match kind {
        "circle" => Box::new(Circle { r: size }),
        _ => Box::new(Square { side: size }),
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let shapes = vec![parse_shape("circle", 1.0), parse_shape("square", 2.0)];
    for s in &shapes {
        println!("a {} with area {:.2}", s.name(), s.area());
    }
    println!("total {:.2}", total_area(&shapes));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_shape("circle", 1.0).name(), "circle");
        assert_eq!(parse_shape("square", 3.0).area(), 9.0);
    }

    #[test]
    fn totals() {
        let shapes = vec![
            parse_shape("square", 2.0),
            parse_shape("square", 1.0),
            parse_shape("circle", 1.0),
        ];
        let expected = 5.0 + std::f64::consts::PI;
        assert!((total_area(&shapes) - expected).abs() < 1e-9);
        assert_eq!(total_area(&[]), 0.0);
    }
}
