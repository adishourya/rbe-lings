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

// `% touch path`
fn touch(path: &Path) -> io::Result<()> {
    // `File::create` would truncate an existing file. Spelling out `truncate(false)` also tells
    // the reader (and clippy) that keeping old contents is deliberate.
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    Ok(())
}

// `% ls dir`
fn ls(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    // `read_dir` returns entries in whatever order the filesystem keeps them.
    names.sort();
    Ok(names)
}

// `% ln -s original link`
fn ln_s(original: &Path, link: &Path) -> io::Result<()> {
    // A relative target is resolved from the link's own directory, not from ours.
    unix::fs::symlink(original, link)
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
        assert_eq!(
            cat(&a.join("b.txt"))?,
            "hello",
            "touch emptied an existing file"
        );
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
