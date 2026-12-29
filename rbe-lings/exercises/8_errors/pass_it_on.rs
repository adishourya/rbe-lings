// GOAL
//   Pass errors on with `?`.
//
// DO
//   1. Write `parse_line(line)`: it gives back a `Result<Expense, String>`. "Tea,350" gives the
//      expense. If `halves` or `number` gives an error, pass on that error.
//   2. Write `parse_all(text)`: it gives back a `Result<Vec<Expense>, String>`, with all lines of
//      the text, or the error of the first bad line. Use `parse_line`.
//
// RULES
//   - Use `halves` and `number`, which are given, with `?`. Leave them, the struct and `main` as
//     they are.
//   - Don't use `unwrap`.
//
// PRINTS, when it's right
//   Ok(Expense { name: "Tea", cents: 350 })
//   Err("no comma: Cake 405")
//
// `rbe` also calls your functions with other values than `main` does.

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

fn main() {
    println!("{:?}", parse_line("Tea,350"));
    println!("{:?}", parse_all("Tea,350\nCake 405"));
}
