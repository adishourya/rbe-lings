# Showing something with many parts

A receipt has a list of items. Now `write!` is called several times, and each time it may fail.
That's what `?` is for:

```rust
use std::fmt;

struct Receipt {
    items: Vec<(String, i32)>,
}

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (name, cents) in &self.items {
            writeln!(f, "{name:<8}{:>4}.{:02}", cents / 100, cents % 100)?;
        }
        write!(f, "{} items", self.items.len())
    }
}

fn main() {
    let r = Receipt {
        items: vec![(String::from("Tea"), 350), (String::from("Cake"), 405)],
    };
    println!("{r}");
}
```

`writeln!` adds the end of the line. The `?` stops at the first problem and passes it on. The last
line has no `?` and no `;`, because its result is the result of the whole.

## `{:>10}` for your own type

If you write `println!("[{:>10}]", time)`, the 10 is ignored, because `write!` doesn't know about
it. If your text should obey the width, make it first and hand it to `f.pad`:

```rust
use std::fmt;

struct Cents(i32);

impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = format!("{}.{:02}", self.0 / 100, self.0 % 100);
        f.pad(&text)
    }
}

fn main() {
    println!("[{:>8}]", Cents(350)); // [    3.50]
}
```

> **Curious?** Why isn't there a `Display` for `Vec`? How should it look: with commas, or one a
> line? With brackets? There's no obvious answer, so the standard library gives only `Debug`,
> `{:?}`. If your list has one right form, wrap it in a struct, as with `Receipt`.
