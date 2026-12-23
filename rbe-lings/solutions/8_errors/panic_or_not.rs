fn total(prices: &[i32]) -> i32 {
    let mut sum = 0;
    for p in prices {
        sum += p;
    }
    sum
}

fn average(prices: &[i32]) -> Option<i32> {
    if prices.is_empty() {
        return None;
    }
    Some(total(prices) / prices.len() as i32)
}

fn print_average(prices: &[i32]) {
    match average(prices) {
        Some(cents) => println!("average: {cents}"),
        None => println!("no prices, no average"),
    }
}

fn main() {
    print_average(&[350, 450]);
    print_average(&[]);
    println!("total: {}", total(&[350, 850]));
}
