// TODO: make all three functions compile, and give back the right thing. Choose `String` where
// something new is made, and `&str` where it's a part of what came in. Don't make a String if you
// don't need one.

fn price_tag(name: &str, cents: i32) -> &str {
    let tag = format!("{name}: {}.{:02}", cents / 100, cents % 100);
    &tag
}

// The part after "EUR ": currency_amount("EUR 12") is "12".
fn currency_amount(text: &str) -> &str {
    let part = String::from(&text[4..]);
    &part
}

// `name` if it isn't empty, otherwise "unknown".
fn name_or_unknown(name: &str) -> &str {
    let result = String::from("unknown");
    if name.is_empty() { &result } else { name }
}

fn main() {
    println!("{}", price_tag("Tea", 350));
    println!("{}", currency_amount("EUR 12"));
    println!("{} {}", name_or_unknown("Ann"), name_or_unknown(""));
}
