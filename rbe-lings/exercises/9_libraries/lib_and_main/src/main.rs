// GOAL
//   Turn a program into a library with a small program. It's a whole package: Cargo.toml,
//   src/main.rs (this file), src/lib.rs, src/money.rs and tests/totals.rs. `o` goes through them.
//   The library is called `shop`.
//
// DO
//   1. In lib.rs, announce money.rs as a public module.
//   2. Move `total` from here to lib.rs, and make it public.
//   3. In money.rs, make `euros` public.
//   4. Here, remove `mod money;`, and bring in both functions from the library with
//      `use shop::...`.
//
// RULES
//   - Leave `main`, Cargo.toml and tests/totals.rs as they are. `rbe` runs the tests in totals.rs
//     too.
//   - Announce money.rs only once, in lib.rs.
//
// PRINTS, when it's right
//   Tea and cake: 7.55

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
