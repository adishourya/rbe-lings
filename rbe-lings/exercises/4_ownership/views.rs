// TODO: write the four functions. Nothing should be copied.
// - `year(date)` and `month(date)`: parts of a date like "2026-12-24", as &str
// - `is_december(date)`: a bool. Use `month`. (You can compare two texts with ==.)
// - `highest(amounts)`: the highest number in a slice of i32. The slice is never empty.

fn year(date: &str) -> &str {
    date
}

fn main() {
    let date = String::from("2026-12-24");
    println!("{} {} {}", year(&date), month(&date), is_december(&date));

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{} {}", highest(&week), highest(&week[5..]));
}
