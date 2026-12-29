// GOAL
//   Keep a diary in a file.
//
// DO
//   1. Write `add(path, line)`: it adds the line, and a line break, at the end of the file. If
//      there's no file yet, it makes one (`create(true)`). It gives back an `io::Result<()>`.
//   2. Write `entries(path)`: it gives back an `io::Result<Vec<String>>` with all lines. If the
//      file doesn't exist, that's an empty Vec and not an error. All other errors are passed on.
//   3. Write `longest(from)`: it takes anything that is `BufRead`, and gives back an
//      `io::Result<Option<String>>` with the longest line, or None if there are no lines.
//
// RULES
//   - `path` is a `&Path`.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   []
//   ["had tea", "had cake"]
//   Some("had cake")
//
// `rbe` also runs the tests at the bottom of this file.

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("rbe-diary-{}.txt", std::process::id()));
    println!("{:?}", entries(&path)?);
    add(&path, "had tea")?;
    add(&path, "had cake")?;
    println!("{:?}", entries(&path)?);
    println!("{:?}", longest(io::BufReader::new(fs::File::open(&path)?))?);
    fs::remove_file(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let path = std::env::temp_dir().join(format!("rbe-diary-test-{}.txt", std::process::id()));
        assert_eq!(entries(&path).unwrap(), Vec::<String>::new());
        add(&path, "one").unwrap();
        add(&path, "two").unwrap();
        let lines = entries(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(lines, vec!["one", "two"]);
        assert!(
            entries(&std::env::temp_dir()).is_err(),
            "a folder isn't a diary"
        );
        assert_eq!(
            longest("a\nccc\nbb".as_bytes()).unwrap(),
            Some(String::from("ccc"))
        );
        assert_eq!(longest("".as_bytes()).unwrap(), None);
    }
}
