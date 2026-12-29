// GOAL
//   Give back an `Option` instead of stopping the program. A new shop has no prices yet, and
//   that's no mistake.
//
// DO
//   1. Change `average` so that it gives back an `Option<i32>`: None for an empty list, and
//      otherwise Some with the average (whole cents, drop the rest).
//   2. Finish `print_average`: print "average: " and the number, or "no prices, no average" if
//      there is none.
//
// RULES
//   - Leave `total` and `main` as they are.
//   - Don't use `unwrap()`.
//
// PRINTS, when it's right
//   average: 400
//   no prices, no average
//   total: 1200

fn total(prices: &[i32]) -> i32 {
    let mut sum = 0;
    for p in prices {
        sum += p;
    }
    sum
}

fn average(prices: &[i32]) -> i32 {
    let first = prices.first().unwrap(); // stops here if there are none
    total(prices) / prices.len() as i32
}

fn print_average(prices: &[i32]) {
    println!("average: {}", average(prices));
}

fn main() {
    print_average(&[350, 450]);
    print_average(&[]);
    println!("total: {}", total(&[350, 850]));
}
