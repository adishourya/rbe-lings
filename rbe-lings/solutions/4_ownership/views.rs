fn year(date: &str) -> &str {
    &date[0..4]
}

fn month(date: &str) -> &str {
    &date[5..7]
}

fn is_december(date: &str) -> bool {
    month(date) == "12"
}

fn highest(amounts: &[i32]) -> i32 {
    let mut most = amounts[0];
    for cents in amounts {
        if *cents > most {
            most = *cents;
        }
    }
    most
}

fn main() {
    let date = String::from("2026-12-24");
    println!("{} {} {}", year(&date), month(&date), is_december(&date));

    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{} {}", highest(&week), highest(&week[5..]));
}
