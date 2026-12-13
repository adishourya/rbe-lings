// Practises: reading a file line by line through a `BufReader`, the page's generic
// `read_lines<P: AsRef<Path>>` helper, and handling each line's `io::Result`.
// RBE: Std misc → File I/O → read_lines
//
// Fill in the `todo!()`s.

use std::fs::File;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

// TODO: open the file and return an iterator over its lines, wrapped in `io::Result`.
// `P: AsRef<Path>` lets callers pass a `&str`, `String`, `&Path` or `PathBuf`.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    todo!()
}

// TODO: add up every line that parses as an `i64` (after trimming); skip lines that don't.
// A read error on any line should be returned as an error.
fn sum_numbers<P: AsRef<Path>>(filename: P) -> io::Result<i64> {
    todo!()
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rbe_file_io3_{}_{}", std::process::id(), name))
}

fn main() {
    let path = temp_path("hosts.txt");
    std::fs::write(&path, "127.0.0.1\n192.168.0.1\n").unwrap();
    if let Ok(lines) = read_lines(&path) {
        for line in lines.map_while(Result::ok) {
            println!("{}", line);
        }
    }
    std::fs::remove_file(&path).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    // Deletes the file when it goes out of scope, even if the test panics first.
    struct TempFile(PathBuf);

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn lines() {
        let file = TempFile(temp_path("lines.txt"));
        std::fs::write(&file.0, "a\nb\n\nc").unwrap();
        let lines: Vec<String> = read_lines(file.0.to_str().unwrap())
            .unwrap()
            .map(|l| l.unwrap())
            .collect();
        assert_eq!(lines, ["a", "b", "", "c"]);
    }

    #[test]
    fn sums() {
        let file = TempFile(temp_path("sums.txt"));
        std::fs::write(&file.0, "10\n  -3 \n\nseven\n25\n").unwrap();
        assert_eq!(sum_numbers(&file.0).unwrap(), 32);
        assert!(sum_numbers(temp_path("missing.txt")).is_err());
    }
}
