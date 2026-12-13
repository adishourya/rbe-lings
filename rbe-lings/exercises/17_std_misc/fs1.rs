// Practises: `std::fs`: `create_dir_all`, `read_dir`, `remove_file`, `remove_dir_all`,
// `OpenOptions`, and symlinks with `std::os::unix::fs::symlink`.
// RBE: Std misc → Filesystem Operations
//
// Fill in `touch`, `ls` and `ln_s`. Everything happens inside a fresh directory under the
// system temp dir, which `Sandbox` deletes (with all its contents) when it is dropped.

use std::fs::{self, File, OpenOptions};
use std::io::{self, prelude::*};
use std::os::unix;
use std::path::{Path, PathBuf};

// `% cat path`
fn cat(path: &Path) -> io::Result<String> {
    let mut s = String::new();
    File::open(path)?.read_to_string(&mut s)?;
    Ok(s)
}

// `% echo s > path`
fn echo(s: &str, path: &Path) -> io::Result<()> {
    File::create(path)?.write_all(s.as_bytes())
}

// TODO: `% touch path`: create the file if it is missing, but never empty an existing one.
// `File::create` would truncate it; use `OpenOptions` and say exactly what you want.
fn touch(path: &Path) -> io::Result<()> {
    todo!()
}

// TODO: `% ls dir`: the names of the entries in `dir`, sorted. Use `fs::read_dir`; every entry
// is an `io::Result<DirEntry>`, and `entry.file_name()` is an `OsString`
// (`.to_string_lossy()` turns it into text).
fn ls(dir: &Path) -> io::Result<Vec<String>> {
    todo!()
}

// TODO: `% ln -s original link`
fn ln_s(original: &Path, link: &Path) -> io::Result<()> {
    todo!()
}

struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Sandbox {
        let dir = std::env::temp_dir().join(format!("rbe_fs1_{}_{}", std::process::id(), name));
        fs::create_dir_all(&dir).unwrap();
        Sandbox(dir)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        // `rm -rf`: removes the directory and everything inside it.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn main() -> io::Result<()> {
    let sandbox = Sandbox::new("main");
    let a = sandbox.0.join("a");
    fs::create_dir_all(a.join("c/d"))?;
    echo("hello", &a.join("b.txt"))?;
    touch(&a.join("c/e.txt"))?;
    ln_s(Path::new("../b.txt"), &a.join("c/b.txt"))?;
    println!("`ls a` = {:?}", ls(&a)?);
    println!("`ls a/c` = {:?}", ls(&a.join("c"))?);
    println!("`cat a/c/b.txt` = {}", cat(&a.join("c/b.txt"))?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_and_ls() -> io::Result<()> {
        let sandbox = Sandbox::new("touch_and_ls");
        let a = sandbox.0.join("a");
        fs::create_dir_all(a.join("c/d"))?;
        echo("hello", &a.join("b.txt"))?;
        touch(&a.join("c/e.txt"))?;
        touch(&a.join("b.txt"))?;
        assert_eq!(cat(&a.join("b.txt"))?, "hello", "touch emptied an existing file");
        assert_eq!(cat(&a.join("c/e.txt"))?, "");
        assert_eq!(ls(&a)?, ["b.txt", "c"]);
        assert_eq!(ls(&a.join("c"))?, ["d", "e.txt"]);
        fs::remove_file(a.join("c/e.txt"))?;
        fs::remove_dir(a.join("c/d"))?;
        assert!(ls(&a.join("c"))?.is_empty());
        assert!(ls(&a.join("missing")).is_err());
        Ok(())
    }

    #[test]
    fn symlinks() -> io::Result<()> {
        let sandbox = Sandbox::new("symlinks");
        let a = sandbox.0.join("a");
        fs::create_dir_all(a.join("c"))?;
        echo("hello", &a.join("b.txt"))?;
        ln_s(Path::new("../b.txt"), &a.join("c/b.txt"))?;
        assert_eq!(fs::read_link(a.join("c/b.txt"))?, Path::new("../b.txt"));
        assert_eq!(cat(&a.join("c/b.txt"))?, "hello");
        Ok(())
    }
}
