// Practises: `File::create` opens a file for writing, creating it or truncating it to empty;
// `write_all` from the `Write` trait writes bytes.
// RBE: Std misc → File I/O → create
//
// Fill in the `todo!()`s.

use std::fs::File;
use std::io::{self, prelude::*};
use std::path::{Path, PathBuf};

static LOREM_IPSUM: &str = "Lorem ipsum dolor sit amet, consectetur adipisicing elit, sed do eiusmod
tempor incididunt ut labore et dolore magna aliqua.
";

// TODO: create (or truncate) the file and write `text` into it.
fn write_text(path: &Path, text: &str) -> io::Result<()> {
    todo!()
}

// TODO: create the file and write each line followed by '\n'. One `File`, several writes.
fn write_lines(path: &Path, lines: &[&str]) -> io::Result<()> {
    todo!()
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rbe_file_io2_{}_{}", std::process::id(), name))
}

fn main() {
    let path = temp_path("lorem_ipsum.txt");
    match write_text(&path, LOREM_IPSUM) {
        Err(why) => panic!("couldn't write to {}: {}", path.display(), why),
        Ok(()) => println!("successfully wrote to {}", path.display()),
    }
    std::fs::remove_file(&path).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes() {
        let path = temp_path("writes.txt");
        let written = write_text(&path, LOREM_IPSUM);
        let back = std::fs::read_to_string(&path);
        let _ = std::fs::remove_file(&path);
        written.unwrap();
        assert_eq!(back.unwrap(), LOREM_IPSUM);
    }

    #[test]
    fn create_truncates() {
        let path = temp_path("truncates.txt");
        write_text(&path, "a much longer first version\n").unwrap();
        write_lines(&path, &["short", "lines"]).unwrap();
        let back = std::fs::read_to_string(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.unwrap(), "short\nlines\n");
    }

    #[test]
    fn missing_directory() {
        let path = temp_path("no_such_dir").join("file.txt");
        assert_eq!(
            write_text(&path, "x").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}
