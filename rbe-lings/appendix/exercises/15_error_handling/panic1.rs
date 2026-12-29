// Practises: `panic!` for unrecoverable errors, and testing it with `#[should_panic]`.
// RBE: Error handling → panic

fn drink(beverage: &str) -> String {
    // TODO: we don't drink lemonade: if `beverage` is "lemonade", panic with "AAAaaaaa!!!!".
    format!("Some refreshing {beverage} is all I need.")
}

fn divide(a: i32, b: i32) -> i32 {
    // TODO: `a / 0` already panics, but its message ("attempt to divide by zero") doesn't say
    // which number. Panic first, with "cannot divide <a> by zero", when `b` is 0.
    a / b
}

fn main() {
    println!("{}", drink("water"));
    println!("{}", divide(10, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_is_fine() {
        assert_eq!(drink("water"), "Some refreshing water is all I need.");
    }

    #[test]
    #[should_panic(expected = "AAAaaaaa!!!!")]
    fn lemonade_panics() {
        drink("lemonade");
    }

    #[test]
    fn divides() {
        assert_eq!(divide(10, 3), 3);
    }

    #[test]
    #[should_panic(expected = "cannot divide 7 by zero")]
    fn divide_by_zero_panics() {
        divide(7, 0);
    }
}
