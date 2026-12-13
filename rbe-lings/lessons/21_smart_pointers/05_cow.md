# Cow: borrow when you can, own when you must

Some functions *usually* return their input unchanged and only *sometimes* need to build a new
value: escaping a string that rarely contains special characters, normalising a path that's
usually already normal, decoding text that is usually valid UTF-8. Returning `String` forces an
allocation every time; returning `&str` makes the "changed" case impossible. `Cow` ("clone on
write") holds either:

```rust,ignore
pub enum Cow<'a, B: ?Sized + ToOwned + 'a> {
    Borrowed(&'a B),
    Owned(<B as ToOwned>::Owned),
}
```

`B` is the *borrowed* type: `Cow<'a, str>` is either a `&'a str` or a `String`;
`Cow<'a, [T]>` is either a `&'a [T]` or a `Vec<T>`. The link between the two is the
[`ToOwned`](https://doc.rust-lang.org/std/borrow/trait.ToOwned.html) trait (a generalised
`Clone`: `str::to_owned` gives a `String`).

## Using it

```rust
use std::borrow::Cow;

// Replace tabs with four spaces, allocating only if there is a tab.
fn expand_tabs(line: &str) -> Cow<'_, str> {
    if line.contains('\t') {
        Cow::Owned(line.replace('\t', "    "))
    } else {
        Cow::Borrowed(line)
    }
}

fn main() {
    for line in ["no tabs here", "\tindented"] {
        let out = expand_tabs(line);
        let kind = match &out {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "owned",
        };
        // `Cow<str>` derefs to `str`, so it's used like a `&str`.
        println!("{kind:8} {:?} ({} bytes)", out, out.len());
    }
}
```

The useful methods:

- `Deref`: a `Cow<str>` is used wherever a `&str` is, with no match needed.
- `to_mut()`: gives a `&mut B::Owned`, cloning into `Owned` first if it was `Borrowed`. This is
  the "clone on write": you pay for the copy only when you actually change something.
- `into_owned()`: the owned value, cloning only if it was borrowed.
- `is_borrowed()` / `is_owned()` are still unstable; `matches!(c, Cow::Borrowed(_))` works.

```rust
use std::borrow::Cow;

fn clamp_all(values: &[i32], max: i32) -> Cow<'_, [i32]> {
    let mut out = Cow::Borrowed(values);
    for i in 0..values.len() {
        if values[i] > max {
            out.to_mut()[i] = max; // the first time: copies the slice into a Vec
        }
    }
    out
}

fn main() {
    println!("{:?}", clamp_all(&[1, 2, 3], 10)); // Borrowed([1, 2, 3])
    println!("{:?}", clamp_all(&[1, 20, 3], 10)); // Owned([1, 10, 3])
}
```

## Where `Cow` shows up in std

- `String::from_utf8_lossy(&[u8]) -> Cow<str>`: borrowed if the bytes were valid UTF-8.
- `Path::to_string_lossy`, `OsStr::to_string_lossy`: same idea.
- Struct fields: `struct Error { message: Cow<'static, str> }` lets you store either a string
  literal (no allocation) or a `format!`ed message.

## Traps

- **The lifetime is real.** A `Cow<'a, str>` that happens to be `Owned` still carries `'a`; you
  can't return it past the input's lifetime. Use `into_owned()` (or `Cow<'static, str>`) for
  that.
- **Don't use `Cow` when you always allocate** (or never do). It adds a branch and a word of
  size for nothing.
- **`to_mut` in a loop** is fine: only the first call clones; later calls find `Owned` and just
  hand out the reference.

## See also

- [`std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html) and
  [`ToOwned`](https://doc.rust-lang.org/std/borrow/trait.ToOwned.html)
- [`String::from_utf8_lossy`](https://doc.rust-lang.org/std/string/struct.String.html#method.from_utf8_lossy)
- Rust Design Patterns: [Use borrowed types for arguments](https://rust-unofficial.github.io/patterns/idioms/coercion-arguments.html)
