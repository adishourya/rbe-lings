// TODO: write both functions with one `match` each, and no `if` on a line of its own. (A condition
// in a pattern is fine.)
//
// - `grade(points)`: 90 to 100 "A", 70 to 89 "B", 50 to 69 "C", 0 to 49 "F", and anything else
//   "not possible"
// - `fizz(n)`: "fizzbuzz" if n can be divided by 3 and by 5, "fizz" if only by 3, "buzz" if only
//   by 5, and otherwise the number itself. Match on the tuple (n % 3, n % 5).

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
