# When a value ends: `Drop`

Since chapter 4 you know that a `String` cleans up when its owner ends. That's a trait, and you can
use it for anything that has to be tidied up:

```rust
struct Timer {
    name: String,
}

impl Drop for Timer {
    fn drop(&mut self) {
        println!("{} finished", self.name);
    }
}

fn work(early: bool) {
    let _timer = Timer { name: String::from("work") };
    if early {
        return; // "work finished" is printed here as well
    }
    println!("working");
}

fn main() {
    work(false);
    work(true);

    let a = Timer { name: String::from("a") };
    let _b = Timer { name: String::from("b") };
    drop(a); // ends it now
    println!("end of main");
} // then b
```

You never call `drop` on the value yourself. It runs by itself, at every way out: the end, an early
`return`, a `?`, even a panic. Variables end in reverse order, the last one first. `drop(a)` is an
ordinary function that takes `a` and does nothing: it's simply where `a` ends.

Files close themselves this way, locks open again, and connections hang up.

> **Footgun** One in Rust: `let _ = Timer { ... };` keeps nothing, so it ends *at once*.
> `let _timer = ...` keeps it until the end of the block. One letter makes the difference, and with
> a lock that matters.

## The usual mistake in C

```c,wrong
int read_config(const char *name) {
    char *buffer = malloc(1000);
    if (name == NULL)
        return -1;       // buffer is never freed
    strcpy(buffer, name);
    free(buffer);
    return 0;
}

int main(void) {
    for (int i = 0; i < 3; i++)
        read_config(NULL);
    printf("done\n");
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

Somebody added the check later and didn't think of the cleanup. A server that runs for weeks slowly
fills all memory like this. Python has `with` for it, if you remember to write it. In Rust there's
nothing to remember.
