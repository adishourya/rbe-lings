trait Area {
    fn area(&self) -> f64;

    fn is_larger_than(&self, limit: f64) -> bool {
        self.area() > limit
    }
}

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Area for f64 {
    fn area(&self) -> f64 {
        *self
    }
}

fn describe(shape: &impl Area) -> &str {
    if shape.is_larger_than(10.0) {
        "large"
    } else {
        "small"
    }
}

fn main() {
    println!("{}", describe(&Square { side: 2.0 }));
    println!("{}", describe(&Circle { radius: 2.0 }));
    println!("{}", describe(&7.5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(Square { side: 3.0 }.area(), 9.0);
        assert!(Circle { radius: 2.0 }.is_larger_than(12.5));
        assert!(!Circle { radius: 2.0 }.is_larger_than(12.6));
        assert_eq!(describe(&10.0), "small");
        assert_eq!(describe(&Square { side: 4.0 }), "large");
    }
}
