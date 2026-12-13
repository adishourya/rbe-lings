// Practises: `panic!` for unrecoverable errors, and testing it with `#[should_panic]`.
// RBE: Error handling → panic

fn drink(beverage: &str) -> String {
    if beverage == "lemonade" {
        // `panic!` stops this thread and unwinds the stack; it never returns, so no `else`
        // is needed.
        panic!("AAAaaaaa!!!!");
    }
    format!("Some refreshing {beverage} is all I need.")
}

fn divide(a: i32, b: i32) -> i32 {
    // Dividing by zero would panic on its own, but with a vaguer message. Checking first lets
    // the panic say what went wrong in the caller's terms.
    if b == 0 {
        panic!("cannot divide {a} by zero");
    }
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
