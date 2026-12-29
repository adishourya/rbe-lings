// Practises: parsing simple arguments with `match`: on how many there are, on the command's
// text, and on whether a number parses.
// RBE: Std misc → Program arguments → Argument parsing
//
// TODO: fill in `parse`. A slice pattern does it in one `match`:
//     match args { [_] => ..., [_, arg] => ..., [_, cmd, num] => ..., _ => ... }
// The rules (args[0] is always the program's path):
//   no arguments                     -> Greet
//   one argument                     -> Answer(true) if it parses as the integer 42, else Answer(false)
//   two: "increase"/"decrease" <int> -> Increase(n) / Decrease(n)
//   two, but <int> isn't an integer  -> Error("second argument not an integer")
//   two, but an unknown command      -> Error("invalid command")
//   anything else                    -> Help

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
    todo!()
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
        assert_eq!(parse_strs(&["prog", "decrease", "-5"]), Action::Decrease(-5));
        assert_eq!(
            parse_strs(&["prog", "increase", "five"]),
            Action::Error("second argument not an integer")
        );
        assert_eq!(parse_strs(&["prog", "double", "5"]), Action::Error("invalid command"));
        assert_eq!(run(parse_strs(&["prog", "decrease", "10"])), "9");
    }
}
