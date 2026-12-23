# Arguments, input, and other programs

What was typed after your program's name comes from `env::args`:

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect(); // the first is the program itself
    match args.first() {
        Some(name) => println!("Hello, {name}!"),
        None => println!("usage: hello NAME"),
    }
}
```

Reading what's typed while it runs:

```rust,ignore
let mut line = String::new();
std::io::stdin().read_line(&mut line)?; // with the end of the line, so:
let name = line.trim();
```

Messages about problems go to `eprintln!`, not `println!`. Then they don't get mixed into the
output if somebody saves that to a file. `std::process::exit(1)` ends the program and says
"failed". It skips every `Drop`, so only call it in `main`.

Starting another program:

```rust
use std::process::Command;

fn main() -> std::io::Result<()> {
    let output = Command::new("echo").arg("two words; and more").output()?;
    let text = String::from_utf8_lossy(&output.stdout); // the output is bytes, maybe not valid text
    println!("{} {}", output.status.success(), text.trim());
    Ok(())
}
```

`output()` waits and collects what it prints. With `status()` the output goes straight to the
screen, and `spawn()` doesn't wait.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    char command[200];
    const char *name = "notes.txt; echo and now I run anything"; // typed by a user
    snprintf(command, sizeof command, "echo reading %s", name);
    system(command);
}
# #include <stdio.h>
# #include <stdlib.h>
```

`system` hands the whole text to a shell, and there `;` begins a new command. With `rm` instead of
`echo`, your files would be gone. That's a *command injection*, and Python's `os.system` has the
same problem. `Command` starts the program directly and gives it each `arg` as it is. There's no
shell to be fooled. (If you start `sh -c` with a text you glued together, you're back where you
started. Rust can't protect you from that.)
