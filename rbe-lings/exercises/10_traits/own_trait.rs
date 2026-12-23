// TODO: make a trait `Area` with
// - `area(&self) -> f64`
// - `is_larger_than(&self, limit: f64) -> bool`, with a default
// Implement it for `Square`, `Circle`, and for `f64`, where the number itself is the area.
// Then write `describe(shape)`: "small" up to 10.0, and "large" above.

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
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
