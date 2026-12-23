fn minutes(hours: i32, minutes: i32) -> i32 {
    hours * 60 + minutes
}

fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn change(paid: i32, price: i32) -> i32 {
    paid - price
}

fn main() {
    println!("{} minutes", minutes(2, 15));
    println!("{:.1} degrees", celsius(68.0));
    println!("{} cents back", change(2000, 1250));
}
