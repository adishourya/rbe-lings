# A struct that borrows

So far your structs owned everything. One can also store a reference. Then it needs a lifetime, because
it mustn't outlive what it points to:

```rust
#[derive(Debug)]
struct Entry<'a> {
    name: &'a str,
    cents: i32,
}

fn read(line: &str) -> Option<Entry<'_>> {
    let (name, cents) = line.split_once(',')?;
    let cents = cents.parse().ok()?;
    Some(Entry { name, cents })
}

fn main() {
    let text = String::from("Tea,350\nCake,405");
    for line in text.lines() {
        println!("{:?}", read(line));
    }
}
```

`Entry<'a>` says "an entry that looks at a text of lifetime `'a`". No name is copied: with a
million lines that saves a million small pieces of memory. `Entry<'_>` means "with the lifetime
that's obvious here", so nobody overlooks that there's a reference inside.

(`.ok()` turns a `Result` into an `Option` and drops the reason.)

With an `impl`, the lifetime comes along, like a `T`:

```rust
struct Entry<'a> {
    name: &'a str,
}

impl<'a> Entry<'a> {
    fn first_word(&self) -> &'a str {
        match self.name.split_once(' ') {
            Some((first, _)) => first,
            None => self.name,
        }
    }
}

fn main() {
    println!("{}", Entry { name: "Green tea" }.first_word());
}
```

**Should you do this?** Rarely at first. A struct with a `String` can go anywhere: into a list, to
another function, back to the caller. One with a reference is tied to its text. It's right for something
short-lived that goes through a big text. If the lifetimes begin to spread through your program,
change to `String`.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    char line[20];
    const char *names[2];
    const char *input[] = { "Tea", "Cake" };
    for (int i = 0; i < 2; i++) {
        strcpy(line, input[i]); // read the next line into the same place
        names[i] = line;        // remember "this name"
    }
    printf("%s %s\n", names[0], names[1]); // Cake Cake
}
# #include <stdio.h>
# #include <string.h>
```

Nearly everyone who reads a file in C does this once. Both names point to the same `line`, and that
gets overwritten. In Rust, `line` can't be changed while a name still looks at it.
