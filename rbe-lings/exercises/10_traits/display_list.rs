use std::fmt;

struct Cents(i32);

struct Path {
    steps: Vec<String>,
}

// TODO:
// - Cents: "3.50", also for amounts below zero: Cents(-350) is "-3.50", and Cents(-5) is "-0.05".
//   It should obey a width, as in {:>8}.
// - Path: the steps with " > " between them: "home > docs > 2026". An empty path is "(nowhere)".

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
