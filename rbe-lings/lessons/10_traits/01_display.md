# Teaching `{}` your type

You've had this error, or will soon:

```rust,compile_fail
struct Expense {
    name: String,
    cents: i32,
}

fn main() {
    let tea = Expense { name: String::from("Tea"), cents: 350 };
    println!("{}", tea); // error: `Expense` doesn't implement `std::fmt::Display`
}
```

`{}` works for numbers and texts. For your type, Rust would have to guess: "Tea 350"? "Tea: 3.50"?
It refuses. *You* know, so you say it:

```rust
use std::fmt;

struct Expense {
    name: String,
    cents: i32,
}

impl fmt::Display for Expense {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}.{:02}", self.name, self.cents / 100, self.cents % 100)
    }
}

fn main() {
    let tea = Expense { name: String::from("Tea"), cents: 350 };
    println!("{tea}"); // Tea: 3.50
    let text = tea.to_string(); // you get this for free
    println!("{}", text.len());
}
```

That's a lot of signs, but you know every one of them by now:

- `Display` is a **trait**: a promise that a type can do something. This one promises "I can be
  shown with `{}`". `impl fmt::Display for Expense` means "this is how `Expense` keeps that
  promise".
- The promise has exactly one method, called `fmt`, and its first line is fixed. Otherwise
  `println!` wouldn't know how to call it.
- `&self`: it only looks at the expense.
- `f: &mut fmt::Formatter`: the place to write to. It's `&mut` because you add text to it.
- `write!(f, ...)` is `println!` into `f`. There's no semicolon: its value is what the method gives
  back.
- `fmt::Result` is a `Result` without a value: writing may fail, if the disk is full for example.

**Why doesn't it just give back a `String`?** Then every number in a long report would first make a
small text on the heap, only to be copied and thrown away. This way it's written straight to where
it's going: the screen, a file, or a `String`. You write it once, and all of them work.

`use std::fmt;` brings in the module, and `fmt::Result` says clearly which `Result` is meant.

## The usual mistake in C

```c,wrong
struct expense { const char *name; int cents; };

void show(char *buf, struct expense e) { // how much room does buf have?
    sprintf(buf, "%s: %d.%02d", e.name, e.cents / 100, e.cents % 100);
}

int main(void) {
    char line[12];
    struct expense e = { "Birthday cake", 2995 };
    show(line, e);                       // needs 21
    printf("%s\n", line);
}
# #include <stdio.h>
```

The caller has to bring a place that's large enough, and guess how large that is. `sprintf` writes
on regardless.
