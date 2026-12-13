// Practises: `File::open` (read-only) and `read_to_string` from the `Read` trait; both return
// `io::Result`, and an `io::Error` has a `kind()` you can match on.
// RBE: Std misc → File I/O → open
//
// Fill in the `todo!()`s. The tests create their files under the system temp directory.

use std::fs::File;
use std::io::{self, prelude::*};
use std::path::{Path, PathBuf};

// TODO: open the file and read all of it into a `String`. Use `?` to pass errors on.
fn read_file(path: &Path) -> io::Result<String> {
    todo!()
}

// The file's contents, or "<missing>" if it doesn't exist, or "<error: {kind:?}>" for any other
// error. `match` on `read_file`, and on `why.kind()` in the error case.
fn read_or_note(path: &Path) -> String {
    todo!()
}

// A unique scratch path, so parallel tests (and other programs) never collide.
fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rbe_file_io1_{}_{}", std::process::id(), name))
}

fn main() {
    let path = temp_path("main.txt");
    std::fs::write(&path, "Hello World!\n").unwrap();
    print!("{} contains:\n{}", path.display(), read_or_note(&path));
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
    fn reads() {
        let file = TempFile(temp_path("reads.txt"));
        std::fs::write(&file.0, "line one\nline two\n").unwrap();
        assert_eq!(read_file(&file.0).unwrap(), "line one\nline two\n");
    }

    #[test]
    fn missing() {
        let path = temp_path("does_not_exist.txt");
        assert_eq!(read_file(&path).unwrap_err().kind(), io::ErrorKind::NotFound);
        assert_eq!(read_or_note(&path), "<missing>");
    }

    #[test]
    fn other_errors() {
        // Reading a directory as a file is an error, but not NotFound.
        let note = read_or_note(&std::env::temp_dir());
        assert!(note.starts_with("<error: "), "got {note:?}");
    }
}
