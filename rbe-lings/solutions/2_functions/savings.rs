fn sum_to(n: i32) -> i32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

fn savings(weeks: i32) -> i32 {
    let mut total = 0;
    for week in 1..=weeks {
        total += week * 100;
    }
    total
}

fn countdown(from: i32) {
    for n in (1..=from).rev() {
        println!("{n}");
    }
    println!("Go!");
}

fn main() {
    println!("{}", sum_to(10));
    println!("{}", savings(52));
    countdown(3);
}
