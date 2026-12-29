// GOAL
//   Print amounts and paths, also inside a column with a fixed width.
//
// DO
//   1. Implement `Display` for `Cents`: 350 is "3.50", -350 is "-3.50", and -5 is "-0.05". It
//      should obey a width, so that `{:>8}` gives 8 characters.
//   2. Implement `Display` for `Path`: the steps with " > " between them, like "home > docs >
//      2026". Without any steps, it's "(nowhere)".
//
// RULES
//   - Leave the types, `main` and the tests as they are.
//
// PRINTS, when it's right
//   [   -3.50]
//   home > docs
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt;

struct Cents(i32);

struct Path {
    steps: Vec<String>,
}

fn main() {
    println!("[{:>8}]", Cents(-350));
    println!(
        "{}",
        Path {
            steps: vec![String::from("home"), String::from("docs")]
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(Cents(350).to_string(), "3.50");
        assert_eq!(Cents(-350).to_string(), "-3.50");
        assert_eq!(Cents(-5).to_string(), "-0.05");
        assert_eq!(format!("[{:>8}]", Cents(1205)), "[   12.05]");
        let steps = vec![
            String::from("home"),
            String::from("docs"),
            String::from("2026"),
        ];
        assert_eq!(Path { steps }.to_string(), "home > docs > 2026");
        assert_eq!(Path { steps: vec![] }.to_string(), "(nowhere)");
    }
}
