A closure is a small function without a name, written in the place where you need it. Python calls
it `lambda`. It can use variables from around it.

<!-- page -->

### When to use it

When you tell another function *what* to do: how to sort, what to filter, what to run on a thread.

```rust
fn main() {
    let budget = 20;
    let mut prices = vec![35, 12, 18, 50];
    prices.retain(|p| *p <= budget); // keeps what fits; `budget` comes from outside
    println!("{prices:?}"); // [12, 18]
}
```

If it gets longer than a few lines, or you need it twice, write a function.

### In C

You pass a function pointer. But a C function can't bring `budget` along. So callbacks in C usually
get an extra `void *user_data`: you pack your variables into a struct, pass its address, and turn it
back with a cast that nobody checks. (The standard `qsort` doesn't even have that parameter.)

### Why Rust does it this way

A closure is exactly that struct, made by the compiler: its fields are the variables you use, and it
has one method. There's nothing on the heap, and the compiler knows the exact type, so it can
usually build the code right into the loop. That's why Rust programmers use closures freely even
where speed matters.
