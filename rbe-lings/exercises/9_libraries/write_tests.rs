// `discount` has two mistakes, both at an edge. The rules are:
// - from 5000 cents: 5 percent off. From 10000 cents: 10 percent off.
// - it's never more than 2000 cents.
//
// TODO: add tests below that fail, until you've found both mistakes. Then correct the function.
// Have at least three tests in the end.

/// How much is taken off.
fn discount(cents: i32) -> i32 {
    if cents > 10000 {
        cents / 10
    } else if cents >= 5000 {
        cents / 20
    } else {
        0
    }
}

fn main() {
    println!("{} {} {}", discount(4999), discount(5000), discount(12000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_orders_get_nothing() {
        assert_eq!(discount(4999), 0);
    }
}
