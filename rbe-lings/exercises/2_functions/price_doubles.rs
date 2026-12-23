// Prices rise 3 percent a year.
//
// TODO: finish both functions.
// - `years_until(start, goal)`: after how many years is the price `goal` or more? Each year it
//   grows by 3 percent of what it is at that moment (whole cents, drop the rest).
// - `next_multiple(n, step)`: the first number after `n` that can be divided by `step` without a
//   rest. next_multiple(10, 4) is 12. Use `loop` and `break` with a value.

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
