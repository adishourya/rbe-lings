fn split_args(args: &[String]) -> (&str, &[String]) {
    // `split_first` hands back the first element and a slice of the rest, without copying.
    match args.split_first() {
        Some((path, rest)) => (path, rest),
        None => ("<unknown>", &[]),
    }
}

fn describe(args: &[String]) -> String {
    let (path, rest) = split_args(args);
    format!(
        "My path is {path}. I got {} arguments: {:?}.",
        rest.len(),
        rest
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("{}", describe(&args));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn splitting() {
        let args = argv(&["./prog", "1", "2", "3"]);
        let (path, rest) = split_args(&args);
        assert_eq!(path, "./prog");
        assert_eq!(rest, ["1", "2", "3"]);
        assert_eq!(split_args(&[]), ("<unknown>", &[][..]));
    }

    #[test]
    fn describing() {
        assert_eq!(
            describe(&argv(&["./prog", "1", "2"])),
            "My path is ./prog. I got 2 arguments: [\"1\", \"2\"]."
        );
        assert_eq!(
            describe(&argv(&["./prog"])),
            "My path is ./prog. I got 0 arguments: []."
        );
    }
}
