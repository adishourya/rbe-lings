use std::fs::File;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    // `BufReader` reads big blocks and hands out lines from memory, instead of asking the OS
    // for every few bytes. Nothing is read until the iterator is used.
    Ok(io::BufReader::new(file).lines())
}

fn sum_numbers<P: AsRef<Path>>(filename: P) -> io::Result<i64> {
    let mut sum = 0;
    for line in read_lines(filename)? {
        // Each line is its own `io::Result`: a read can fail halfway through a file.
        if let Ok(n) = line?.trim().parse::<i64>() {
            sum += n;
        }
    }
    Ok(sum)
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
