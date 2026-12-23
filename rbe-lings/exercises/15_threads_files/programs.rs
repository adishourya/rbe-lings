use std::process::Command;

// TODO:
// - `parse_args(args)`: reads what comes after the program's name.
//   - ["add", "Tea", "350"] is Action::Add { name, cents }
//   - ["list"] is Action::List
//   - anything else is an error that begins with "usage: "
// - `first_line(program, args)`: starts a program and gives back the first line it prints. None if
//   it can't be started, fails, or prints nothing.

#[derive(Debug, PartialEq)]
enum Action {
    Add { name: String, cents: i32 },
    List,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(action) => println!("{action:?}"),
        Err(message) => eprintln!("{message}"),
    }
    println!("{:?}", first_line("rustc", &["--version"]).is_some());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let parse = |text: &str| {
            parse_args(
                &text
                    .split_whitespace()
                    .map(String::from)
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(parse("list"), Ok(Action::List));
        assert_eq!(
            parse("add Tea 350"),
            Ok(Action::Add {
                name: String::from("Tea"),
                cents: 350
            })
        );
        for bad in ["", "add Tea", "add Tea x", "list all", "remove"] {
            assert!(parse(bad).unwrap_err().starts_with("usage: "), "{bad:?}");
        }
        assert!(
            first_line("rustc", &["--version"])
                .unwrap()
                .starts_with("rustc ")
        );
        assert_eq!(first_line("no-such-program", &[]), None);
        assert_eq!(first_line("rustc", &["--no-such-option"]), None);
    }
}
