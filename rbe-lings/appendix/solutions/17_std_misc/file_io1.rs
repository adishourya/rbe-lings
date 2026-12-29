use std::fs::File;
use std::io::{self, prelude::*};
use std::path::{Path, PathBuf};

fn read_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    // `file` goes out of scope here, and dropping it closes the file.
    Ok(s)
}

fn read_or_note(path: &Path) -> String {
    match read_file(path) {
        Ok(s) => s,
        Err(why) => match why.kind() {
            io::ErrorKind::NotFound => "<missing>".to_string(),
            kind => format!("<error: {kind:?}>"),
        },
    }
}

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
        assert_eq!(
            read_file(&path).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(read_or_note(&path), "<missing>");
    }

    #[test]
    fn other_errors() {
        // Reading a directory as a file is an error, but not NotFound.
        let note = read_or_note(&std::env::temp_dir());
        assert!(note.starts_with("<error: "), "got {note:?}");
    }
}
