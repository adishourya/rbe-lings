// A whole package this time: Cargo.toml, src/ and tests/. (`o` goes through the files.)
//
// TODO: turn it into a library with a small program.
// 1. lib.rs announces money.rs, and has the function `total`.
// 2. main.rs uses both from the library `shop`.
// 3. tests/totals.rs has to compile: it shows what should be public.

mod money;

fn total(prices: &[i32]) -> i32 {
    let mut sum = 0;
    for cents in prices {
        sum += cents;
    }
    sum
}

fn main() {
    println!("Tea and cake: {}", money::euros(total(&[350, 405])));
}
