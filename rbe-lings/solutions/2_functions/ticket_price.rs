fn ticket(age: i32) -> i32 {
    if age < 4 {
        0
    } else if age < 18 {
        600
    } else if age >= 65 {
        800
    } else {
        1200
    }
}

fn is_weekend(day: i32) -> bool {
    day == 6 || day == 7
}

fn main() {
    println!("{} {} {} {}", ticket(2), ticket(10), ticket(30), ticket(70));
    println!("{}", is_weekend(6));
}
