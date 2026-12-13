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

// TODO: this signature doesn't compile. A function must return one concrete, sized type, but
// here it returns either a `Circle` or a `Square`. Fix the return type and the two arms.
fn parse_shape(kind: &str, size: f64) -> Shape {
    match kind {
        "circle" => Circle { r: size },
        _ => Square { side: size },
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    // TODO: the sum of the areas of all the shapes.
    todo!()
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
