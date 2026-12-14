# Macros: what the `!` means

**The quirk:** `println!`, `format!` and `vec!` end in `!`. The `!` means *macro*: code that
writes code, at compile time. For the first thirteen chapters you only *use* macros. That's
the same as calling a function, plus a `!`.

## Why `println` isn't a function

A Rust function has a fixed number of typed parameters. But `println!` takes one argument, or
three, or ten, of any types:

```rust
fn main() {
    let x = 3;
    let name = "Ada";
    println!("plain");
    println!("{} and {}", x, name);
    println!("{x} and {name}"); // variables captured by name
}
```

A function can't do that. A macro can: before compiling, `println!(...)` is expanded into
ordinary Rust that formats each argument. A bonus: the format string is checked at **compile
time**. One `{}` too many or too few is a compile error, not a crash or a silent bug.

## f-strings and `format!`

`format!` builds a `String`; `println!` prints one plus a newline; `print!` skips the newline.

| Python | Rust |
| --- | --- |
| `f"{x}"` | `format!("{x}")` |
| `f"{x!r}"` | `format!("{x:?}")` |
| `f"{y:.2f}"` | `format!("{y:.2}")` |
| `f"{n:>5}"` | `format!("{n:>5}")` |

```rust
fn main() {
    let y = 3.14159;
    let v = vec![1, 2, 3];
    let s = format!("{y:.2} {v:?}"); // "3.14 [1, 2, 3]"
    println!("{s}");
}
```

`{}` uses the type's `Display` (like `str()`), `{:?}` uses `Debug` (like `repr()`). Captured
names like `{x}` only work for plain variables; for `{self.x}` or `{a + b}` write
`format!("{}", a + b)`.

## Other macros you'll meet early

- `vec![1, 2, 3]`: build a `Vec`, like `[1, 2, 3]`.
- `assert!(cond)` and `assert_eq!(a, b)`: like `assert`, and `assert_eq!` prints both sides
  when they differ.
- `panic!("msg")`: stop the program with an error. Like an uncaught `raise`.
- `todo!()`: "not written yet"; panics if reached. Many exercises start with it.
- `write!(f, ...)`: like `format!`, but writes into `f`. You'll use it for `Display`.

## Writing one (chapter 14) is pattern matching on code

Writing macros looks daunting, but a `macro_rules!` macro is a `match` whose patterns match
*code* instead of values:

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

macro_rules! maximum {
    ($a:expr) => { $a };
    ($a:expr, $($rest:expr),+) => {
        std::cmp::max($a, maximum!($($rest),+))
    };
}

fn main() {
    println!("{}", square!(7)); // expands to 7 * 7
    println!("{}", maximum!(3, 9, 4)); // 9
}
```

`$x:expr` means "match one expression and call it `$x`". The arm on the right is the code
that gets pasted in. `$(...),+` means "one or more, separated by commas". That is most of it.
Until chapter 14, just remember: `!` = macro, and you call it like a function.

## Where the book covers this

- [Formatted print](https://doc.rust-lang.org/rust-by-example/hello/print.html)
- [Formatting](https://doc.rust-lang.org/rust-by-example/hello/print/fmt.html)
- [macro_rules!](https://doc.rust-lang.org/rust-by-example/macros.html)
- [`std::fmt` syntax](https://doc.rust-lang.org/std/fmt/index.html#syntax)
