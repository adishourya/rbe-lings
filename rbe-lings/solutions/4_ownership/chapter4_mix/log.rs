use crate::money::euros;

pub fn add(text: &mut String, total: &mut i32, date: &str, name: &str, cents: i32) {
    let line = format!("{date} {name:<6}{:>8}\n", euros(cents));
    text.push_str(&line);
    *total += cents;
}

pub fn is_december(date: &str) -> bool {
    &date[5..7] == "12"
}
