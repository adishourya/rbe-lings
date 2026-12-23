# Numbers

Every value has a **type**: what kind of thing it is. Rust works it out from what you write. You
can also say it yourself, after a colon:

```rust
fn main() {
    let guests = 3; // Rust picks i32, a whole number
    let height = 1.8; // and here f64, a number with a decimal point
    let seats: u8 = 40; // we ask for u8
    println!("{guests} {height} {seats}");
}
```

A variable keeps its type for good. `seats` can't become a text later, as it could in Python.

## Sizes

- `i32`: whole numbers, from about minus 2 billion to 2 billion. The usual choice.
- `i64`: the same, but far larger.
- `u8`, `u32`, `u64`: `u` is for *unsigned*, so never below zero. The number says how many bits it
  takes. `u8` goes from 0 to 255.
- `usize`: for counting and positions. You'll need it for lists, in the next chapter.
- `f64`: numbers with a decimal point.

Python has one `int` that grows as needed. Rust lets you choose, because size matters if you store
a million of them, and because the processor works with fixed sizes too.

## Calculating

`+ - * /` do what you expect, and `%` gives the remainder. Two whole numbers divide to a whole
number, and the rest is dropped:

```rust
fn main() {
    println!("{}", 17 / 5); // 3
    println!("{}", 17 % 5); // 2
    println!("{}", 17.0 / 5.0); // 3.4
}
```

> **Footgun** Don't keep money in an `f64`. It can't store most decimal fractions exactly: `0.1 +
> 0.2` gives `0.30000000000000004`, in Python and C as well. Count whole cents. That's what we'll
> do in this course.
