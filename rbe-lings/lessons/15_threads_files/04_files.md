# Files

```rust
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rbe-notes.txt");

    fs::write(&path, "tea\ncake\n")?; // makes it, or replaces what was there
    let text = fs::read_to_string(&path)?;
    println!("{} lines", text.lines().count());

    match fs::read_to_string("no-such-file.txt") {
        Ok(text) => println!("{text}"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => println!("not there, so start empty"),
        Err(e) => return Err(e),
    }
    fs::remove_file(&path)
}
```

`io::Result<()>` is short for `Result<(), io::Error>`. A path is a `PathBuf`, and `join` adds a
part with the right separator for your system. (`Path` is to `PathBuf` as `str` is to `String`.)

For large files, read line by line. Adding to the end needs a bit more:

```rust
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rbe-log.txt");
    fs::write(&path, "first\n")?;

    let mut file = OpenOptions::new().append(true).open(&path)?;
    writeln!(file, "second")?;
    drop(file); // closed here; otherwise at the end of the block

    for line in BufReader::new(File::open(&path)?).lines() {
        println!("{}", line?); // each line may fail
    }
    fs::remove_file(&path)
}
```

`writeln!` is the one from `Display`: a file is just another place to write to. The `BufReader`
fetches larger pieces at once. Asking the system for each few bytes would be slow.

Functions are easier to test if they don't take a file but anything you can read from:
`fn count(from: impl BufRead)`. In a test you give them `"tea\ncake".as_bytes()`.

## The usual mistake in C

```c,wrong
int main(void) {
    FILE *f = fopen("/tmp/rbe-name.txt", "w");
    fputs("Bartholomew-Maximilian", f);
    fclose(f);

    char name[10];
    f = fopen("/tmp/rbe-name.txt", "r");
    fscanf(f, "%s", name); // reads as much as there is, into 10 places
    printf("%s\n", name);
}
# #include <stdio.h>
```

Whoever writes the file decides what gets overwritten in your program. In 1988, the first big
internet worm got in through a function just like this, `gets`. It took until 2011 for `gets` to be
removed from C. In Rust, `read_to_string` makes as much room as it needs.
