// GOAL
//   Make a trait of your own, and implement it for three types.
//
// DO
//   1. Make a trait `Area` with the method `area(&self) -> f64`.
//   2. Give the trait a second method, `is_larger_than(&self, limit: f64) -> bool`, with a default
//      body: is the area greater than `limit`?
//   3. Implement `Area` for `Square`, for `Circle` (use `std::f64::consts::PI`), and for `f64`,
//      where the number itself is the area.
//   4. Write `describe(shape)`: it takes a reference to anything that has `Area`, and gives back
//      "large" if its area is greater than 10.0, and otherwise "small".
//
// RULES
//   - Leave the two structs, `main` and the tests as they are.
//
// PRINTS, when it's right
//   small
//   large
//   small
//
// `rbe` also runs the tests at the bottom of this file.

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
