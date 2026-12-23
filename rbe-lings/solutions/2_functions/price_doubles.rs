fn years_until(start: i32, goal: i32) -> i32 {
    let mut price = start;
    let mut years = 0;
    while price < goal {
        price += price * 3 / 100;
        years += 1;
    }
    years
}

fn next_multiple(n: i32, step: i32) -> i32 {
    let mut candidate = n + 1;
    loop {
        if candidate % step == 0 {
            break candidate;
        }
        candidate += 1;
    }
}

fn main() {
    println!("{} years", years_until(1000, 2000));
    println!("{}", next_multiple(10, 4));
}
