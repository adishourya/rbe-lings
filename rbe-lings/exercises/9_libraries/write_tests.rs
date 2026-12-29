// GOAL
//   Find two mistakes with tests of your own, and correct them.
//
// DO
//   1. Add at least two tests at the bottom, for the amounts where one of the rules below begins
//      or ends, until you have found both mistakes. Each mistake should make a test fail.
//   2. Then correct `discount`, so that all tests pass.
//
// RULES
//   - Have at least three tests in the end, and use `assert_eq!`.
//   - Leave `main` as it is.
//
// What `discount(cents)` should give back:
//     below 5000 cents         nothing off
//     from 5000 cents on       5 percent off
//     from 10000 cents on      10 percent off
//     but never more than      2000 cents off
//
// PRINTS, when it's right
//   0 250 1200
//
// `rbe` also calls your functions with other values than `main` does.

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
