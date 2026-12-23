use std::fmt;

struct Cents(i32);

struct Path {
    steps: Vec<String>,
}

impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let cents = self.0.abs();
        f.pad(&format!("{sign}{}.{:02}", cents / 100, cents % 100))
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.steps.is_empty() {
            return write!(f, "(nowhere)");
        }
        for (i, step) in self.steps.iter().enumerate() {
            if i > 0 {
                write!(f, " > ")?;
            }
            write!(f, "{step}")?;
        }
        Ok(())
    }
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
