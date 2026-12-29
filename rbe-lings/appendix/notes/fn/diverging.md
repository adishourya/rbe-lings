`!` is the type of something that never returns: a function that ends the program, or an endless
loop.

<!-- page -->

### When to use it

You'll rarely write it yourself. You use it all the time, though:

```rust
fn main() {
    let input = "17";
    let age: u32 = match input.parse() {
        Ok(n) => n,
        Err(_) => panic!("not a number"), // type `!`, fits where a u32 is expected
    };
    println!("{age}");
}
```

Both arms of a `match` need the same type. `panic!`, `return`, `continue` and `todo!()` never
deliver a value, so they fit anywhere.

### In C, and why Rust differs

C has `_Noreturn` (now `[[noreturn]]`) as a hint to the compiler. If the function returns after all,
that's undefined behaviour. In Rust `!` is a real type, and the compiler checks that the function
indeed never returns.
