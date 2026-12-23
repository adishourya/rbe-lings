use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

// TODO: a diary in a file.
// - `add(path, line)`: adds a line at the end. If there's no file yet, it's made (`create(true)`).
// - `entries(path)`: all lines. A file that doesn't exist is no error, but an empty diary. All
//   other errors are passed on.
// - `longest(from)`: the longest line of anything one can read lines from. None if there are no
//   lines.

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
