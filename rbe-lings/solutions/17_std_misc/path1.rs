use std::path::{Path, PathBuf};

fn build(base: &str, parts: &[&str]) -> PathBuf {
    let mut path = PathBuf::from(base);
    for part in parts {
        // `push` adds a component with the platform's separator.
        path.push(part);
    }
    path
}

fn rename(path: &Path, new_name: &str) -> PathBuf {
    // `to_path_buf` makes an owned copy we are allowed to change.
    let mut new_path = path.to_path_buf();
    new_path.set_file_name(new_name);
    new_path
}

fn backup(path: &Path) -> PathBuf {
    path.with_extension("bak")
}

fn describe(path: &Path) -> (Option<&str>, Option<&str>) {
    // These return `&OsStr`; `to_str` is a check (not a copy) that the bytes are UTF-8.
    (
        path.file_stem().and_then(|s| s.to_str()),
        path.extension().and_then(|s| s.to_str()),
    )
}

fn main() {
    let path = build(".", &["a", "b", "c", "myfile.tar.gz"]);
    match rename(&path, "package.tgz").to_str() {
        None => panic!("new path is not a valid UTF-8 sequence"),
        Some(s) => println!("new path is {}", s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building() {
        assert_eq!(build("a", &["b", "c.txt"]), Path::new("a/b/c.txt"));
        assert_eq!(build("a", &[]), Path::new("a"));
    }

    #[test]
    fn renaming() {
        let p = Path::new("a/b/myfile.tar.gz");
        assert_eq!(rename(p, "package.tgz"), Path::new("a/b/package.tgz"));
        assert_eq!(
            backup(Path::new("notes/today.txt")),
            Path::new("notes/today.bak")
        );
    }

    #[test]
    fn describing() {
        assert_eq!(
            describe(Path::new("a/b/report.pdf")),
            (Some("report"), Some("pdf"))
        );
        assert_eq!(describe(Path::new("Makefile")), (Some("Makefile"), None));
        assert_eq!(Path::new("a/b/report.pdf").parent(), Some(Path::new("a/b")));
    }
}
