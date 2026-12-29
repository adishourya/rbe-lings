// GOAL
//   Use loops that run until something is reached.
//
// DO
//   1. Finish `years_until(start, goal)`: each year the price grows by 3 percent of what it is at
//      that moment (in whole cents, drop the rest). Give back after how many years it's `goal` or
//      more. If `start` is already `goal` or more, that's 0.
//   2. Finish `next_multiple(n, step)`: the first number greater than `n` that can be divided by
//      `step` without a rest. next_multiple(10, 4) is 12, and next_multiple(12, 4) is 16.
//
// RULES
//   - In `next_multiple`, keep the `loop`, and give the number back with `break`.
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   24 years
//   12
//
// `rbe` also calls your functions with other values than `main` does.

fn years_until(start: i32, goal: i32) -> i32 {
    let mut price = start;
    let mut years = 0;
    years
}

fn next_multiple(n: i32, step: i32) -> i32 {
    let mut candidate = n + 1;
    loop {
        break 0;
    }
}

fn main() {
    println!("{} years", years_until(1000, 2000));
    println!("{}", next_multiple(10, 4));
}
