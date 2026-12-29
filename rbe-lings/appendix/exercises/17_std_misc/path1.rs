// Practises: `Path` (borrowed, like `str`) and `PathBuf` (owned, like `String`): `join`, `push`,
// `set_file_name`, `with_extension`, `file_stem`/`extension`/`parent`, and `to_str` (which can
// fail, because paths need not be UTF-8).
// RBE: Std misc → Path
//
// Fill in the `todo!()`s. Don't build paths by gluing strings with "/".

use std::path::{Path, PathBuf};

// TODO: `base` joined with every part in order: ("a", ["b", "c.txt"]) -> "a/b/c.txt".
fn build(base: &str, parts: &[&str]) -> PathBuf {
    todo!()
}

// Same directory, different file name: ("a/b/myfile.tar.gz", "package.tgz") -> "a/b/package.tgz"
fn rename(path: &Path, new_name: &str) -> PathBuf {
    todo!()
}

// The path with its extension replaced by "bak": "notes/today.txt" -> "notes/today.bak"
fn backup(path: &Path) -> PathBuf {
    todo!()
}

// (file stem, extension) as `&str`s, if present: "a/b/report.pdf" -> (Some("report"), Some("pdf"))
fn describe(path: &Path) -> (Option<&str>, Option<&str>) {
    todo!()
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
        assert_eq!(backup(Path::new("notes/today.txt")), Path::new("notes/today.bak"));
    }

    #[test]
    fn describing() {
        assert_eq!(describe(Path::new("a/b/report.pdf")), (Some("report"), Some("pdf")));
        assert_eq!(describe(Path::new("Makefile")), (Some("Makefile"), None));
        assert_eq!(Path::new("a/b/report.pdf").parent(), Some(Path::new("a/b")));
    }
}
