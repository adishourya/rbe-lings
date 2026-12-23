fn main() {
    let total_cents = 1050;
    let cups = 3;

    let average: f64 = total_cents as f64 / cups as f64 / 100.0;

    println!("Average: {average} euro");
}
