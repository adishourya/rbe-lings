// GOAL
//   Use patterns with ranges, tuples and `_`.
//
// DO
//   1. Finish the `match` in `grade(points)`: 90 to 100 is "A", 70 to 89 "B", 50 to 69 "C", 0 to
//      49 "F", and everything else "not possible".
//   2. Write `fizz(n)`: it takes an i32 and gives back a String. That's "fizzbuzz" if n can be
//      divided by 3 and by 5, "fizz" if only by 3, "buzz" if only by 5, and otherwise the number
//      itself, like "7". Match on the tuple `(n % 3, n % 5)`.
//
// RULES
//   - One `match` in each function, and no `if` lines. (An `if` inside a pattern is fine.)
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   A C not possible
//   1 2 fizz 4 buzz fizz 7 8 fizz buzz 11 fizz 13 14 fizzbuzz
//
// `rbe` also calls your functions with other values than `main` does.

fn grade(points: i32) -> String {
    let text = match points {
        _ => "not possible",
    };
    String::from(text)
}

fn main() {
    println!("{} {} {}", grade(95), grade(50), grade(101));
    for n in 1..=15 {
        print!("{} ", fizz(n));
    }
    println!();
}
