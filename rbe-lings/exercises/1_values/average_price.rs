// TODO: this doesn't compile, because it mixes whole numbers and decimals. Convert with `as`, and
// don't change the first two lines. It should print "Average: 3.5 euro".

fn main() {
    let total_cents = 1050;
    let cups = 3;

    let average: f64 = total_cents / cups / 100.0;

    println!("Average: {average} euro");
}
