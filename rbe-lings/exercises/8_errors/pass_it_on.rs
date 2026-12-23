#[derive(Debug, PartialEq)]
struct Expense {
    name: String,
    cents: i32,
}

fn number(text: &str) -> Result<i32, String> {
    match text.trim().parse() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

fn halves(line: &str) -> Result<(&str, &str), String> {
    match line.split_once(',') {
        Some(both) => Ok(both),
        None => Err(format!("no comma: {line}")),
    }
}

// TODO: use `?` with the two functions above.
// - `parse_line("Tea,350")` gives the expense, or the first error.
// - `parse_all(text)` gives all lines, or the first error.

fn main() {
    println!("{:?}", parse_line("Tea,350"));
    println!("{:?}", parse_all("Tea,350\nCake 405"));
}
