# Documentation that's always right

Three slashes make a comment that belongs to what follows:

```rust
/// The price with 21 percent VAT, in cents.
///
/// Rounds down.
///
/// # Examples
///
/// ```
/// assert_eq!(shop::with_vat(1000), 1210);
/// ```
pub fn with_vat(net: i32) -> i32 {
    net + net * 21 / 100
}

fn main() {
    println!("{}", with_vat(1000));
}
```

`cargo doc --open` turns these into web pages, the same kind you see on docs.rs. Your editor shows
them when you point at the function.

The best part: `cargo test` **runs the examples** of a library. If you change the function and
forget the comment, a test fails. So examples in Rust documentation work.

Two slashes and an exclamation mark, `//!`, describe the file they're in, at the top of `lib.rs`
for example.

Good comments say what the reader can't see: what's rounded, when it panics, what the unit is.
"Adds a and b" above `fn add` helps nobody.
