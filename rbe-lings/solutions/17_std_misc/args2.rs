#[derive(Debug, PartialEq)]
enum Action {
    Greet,
    Answer(bool),
    Increase(i32),
    Decrease(i32),
    Error(&'static str),
    Help,
}

fn parse(args: &[String]) -> Action {
    match args {
        [_] => Action::Greet,
        // `parse` returns a `Result`; matching on `Ok(42)` checks both "is a number" and "is 42".
        [_, arg] => Action::Answer(matches!(arg.parse::<i32>(), Ok(42))),
        // Check the number first: a bad number is reported even for an unknown command.
        [_, cmd, num] => match (cmd.as_str(), num.parse::<i32>()) {
            (_, Err(_)) => Action::Error("second argument not an integer"),
            ("increase", Ok(n)) => Action::Increase(n),
            ("decrease", Ok(n)) => Action::Decrease(n),
            _ => Action::Error("invalid command"),
        },
        _ => Action::Help,
    }
}

fn run(action: Action) -> String {
    match action {
        Action::Greet => "My name is 'match_args'. Try passing some arguments!".to_string(),
        Action::Answer(true) => "This is the answer!".to_string(),
        Action::Answer(false) => "This is not the answer.".to_string(),
        Action::Increase(n) => (n + 1).to_string(),
        Action::Decrease(n) => (n - 1).to_string(),
        Action::Error(e) => format!("error: {e}"),
        Action::Help => "usage:
match_args <string>
    Check whether given string is the answer.
match_args {increase|decrease} <integer>
    Increase or decrease given integer by one."
            .to_string(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("{}", run(parse(&args)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(items: &[&str]) -> Action {
        let args: Vec<String> = items.iter().map(|s| s.to_string()).collect();
        parse(&args)
    }

    #[test]
    fn counts() {
        assert_eq!(parse_strs(&["prog"]), Action::Greet);
        assert_eq!(parse_strs(&["prog", "a", "b", "c"]), Action::Help);
        assert_eq!(parse_strs(&[]), Action::Help);
    }

    #[test]
    fn answers() {
        assert_eq!(parse_strs(&["prog", "42"]), Action::Answer(true));
        assert_eq!(parse_strs(&["prog", "41"]), Action::Answer(false));
        assert_eq!(parse_strs(&["prog", "forty-two"]), Action::Answer(false));
    }

    #[test]
    fn commands() {
        assert_eq!(parse_strs(&["prog", "increase", "5"]), Action::Increase(5));
        assert_eq!(
            parse_strs(&["prog", "decrease", "-5"]),
            Action::Decrease(-5)
        );
        assert_eq!(
            parse_strs(&["prog", "increase", "five"]),
            Action::Error("second argument not an integer")
        );
        assert_eq!(
            parse_strs(&["prog", "double", "5"]),
            Action::Error("invalid command")
        );
        assert_eq!(run(parse_strs(&["prog", "decrease", "10"])), "9");
    }
}
