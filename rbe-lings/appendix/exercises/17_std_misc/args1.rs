// Practises: program arguments: `std::env::args()` yields the program's path first, then each
// argument as a `String`. Here the logic takes a slice, so the tests can pass any "argv".
// RBE: Std misc → Program arguments
//
// Fill in the `todo!()`s.

// TODO: split argv into the program's path and the real arguments. An empty argv has no path;
// use "<unknown>" for it.
fn split_args(args: &[String]) -> (&str, &[String]) {
    todo!()
}

// "My path is ./prog. I got 2 arguments: [\"1\", \"2\"]." (the arguments with {:?})
fn describe(args: &[String]) -> String {
    todo!()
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
