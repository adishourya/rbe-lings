// GOAL
//   Read the arguments of a program, and start another program.
//
// DO
//   1. Write `parse_args(args)`: it takes a `&[String]` (what comes after the program's name), and
//      gives back a `Result<Action, String>`.
//   2. ["add", "Tea", "350"] gives Action::Add with this name and these cents. ["list"] gives
//      Action::List. Anything else is an error that begins with "usage: ", also if there are too
//      many words or the cents aren't a number.
//   3. Write `first_line(program, args)`: it takes a `&str` and a `&[&str]`, starts that program,
//      and gives back the first line it prints, as an `Option<String>`. If it can't be started,
//      ends with a failure, or prints nothing, that's None.
//
// RULES
//   - Leave `Action`, `main` and the tests as they are.
//
// `rbe` starts this program without arguments, so it also prints your "usage: ..." line as an
// error.
//
// PRINTS, when it's right
//   true
//
// `rbe` also runs the tests at the bottom of this file.

use std::process::Command;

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
