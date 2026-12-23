use std::process::Command;

#[derive(Debug, PartialEq)]
enum Action {
    Add { name: String, cents: i32 },
    List,
}

fn parse_args(args: &[String]) -> Result<Action, String> {
    let usage = String::from("usage: expenses list | add NAME CENTS");
    let words: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    match words.as_slice() {
        ["list"] => Ok(Action::List),
        ["add", name, cents] => match cents.parse() {
            Ok(cents) => Ok(Action::Add {
                name: name.to_string(),
                cents,
            }),
            Err(_) => Err(usage),
        },
        _ => Err(usage),
    }
}

fn first_line(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().next().map(String::from)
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
