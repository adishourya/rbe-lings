fn grade(points: i32) -> String {
    let text = match points {
        90..=100 => "A",
        70..=89 => "B",
        50..=69 => "C",
        0..=49 => "F",
        _ => "not possible",
    };
    String::from(text)
}

fn fizz(n: i32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => String::from("fizzbuzz"),
        (0, _) => String::from("fizz"),
        (_, 0) => String::from("buzz"),
        _ => format!("{n}"),
    }
}

fn main() {
    println!("{} {} {}", grade(95), grade(50), grade(101));
    for n in 1..=15 {
        print!("{} ", fizz(n));
    }
    println!();
}
