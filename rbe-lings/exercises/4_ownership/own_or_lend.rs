// GOAL
//   Decide when a function has to give back a new `String`, and when a `&str` is enough. None of
//   the three compiles yet.
//
// DO
//   1. Repair `price_tag(name, cents)`: give back a text like "Tea: 3.50". This one makes
//      something new.
//   2. Repair `currency_amount(text)`: give back the part after "EUR ". currency_amount("EUR 12")
//      is "12".
//   3. Repair `name_or_unknown(name)`: give back `name`, or "unknown" if it's empty.
//
// RULES
//   - Only `price_tag` may make a new text, with the `format!` that's there. Don't use
//     `String::from` or `to_string` anywhere.
//   - Change what a function gives back to `String` only where it has to be. Leave `main` as it
//     is.
//
// PRINTS, when it's right
//   Tea: 3.50
//   12
//   Ann unknown
//
// `rbe` also calls your functions with other values than `main` does.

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
