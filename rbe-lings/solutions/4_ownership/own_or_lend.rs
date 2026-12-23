fn price_tag(name: &str, cents: i32) -> String {
    format!("{name}: {}.{:02}", cents / 100, cents % 100)
}

// The part after "EUR ": currency_amount("EUR 12") is "12".
fn currency_amount(text: &str) -> &str {
    &text[4..]
}

// `name` if it isn't empty, otherwise "unknown".
fn name_or_unknown(name: &str) -> &str {
    if name.is_empty() { "unknown" } else { name }
}

fn main() {
    println!("{}", price_tag("Tea", 350));
    println!("{}", currency_amount("EUR 12"));
    println!("{} {}", name_or_unknown("Ann"), name_or_unknown(""));
}
