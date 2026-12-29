A variable lives until the closing `}` of its block, as in C. (In Python it lives until the end of
the function.) And there's a surprise: you may declare the same name again. That's called
*shadowing*.

<!-- page -->

### When to use shadowing

When a value goes through a few steps and only the last one matters:

```rust
fn main() {
    let input = "  42 ";
    let input = input.trim();
    let input: u32 = input.parse().unwrap();
    println!("{}", input + 1);
}
```

That beats `input_str`, `input_trimmed`, `input_number`, and nobody can use the untrimmed one by
mistake further down. Don't do it with two values that have nothing to do with each other.

### In C, and why Rust differs

C allows shadowing only in an inner block; twice in the same block is an error. There, a second `x`
really would be confusing, because variables change all the time. In Rust, `let` always makes a
*new* variable, so its type may differ too, and the result can stay without `mut`.

The end of the block matters more in Rust than in C: that's when values are cleaned up. Memory is
freed, files are closed, locks are released.
