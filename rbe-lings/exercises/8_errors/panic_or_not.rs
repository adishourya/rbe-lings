// An empty list of prices isn't a mistake in the program: a new shop has none.
//
// TODO: `average` panics for an empty list. Change it so that it gives back an Option, and finish
// `print_average`.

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
