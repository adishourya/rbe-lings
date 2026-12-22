In C, `if` *does* something and `a + b` *is* something. In Rust nearly everything *is* something: a
block, an `if`, a `match` and a loop all have a value.

<!-- page -->

### When to use it

When several branches calculate the same variable, put the variable outside:

```rust
fn main() {
    let weight_kg = 3;
    let postage = if weight_kg < 2 { 4 } else { 9 };
    println!("{postage} euros");
}
```

### In C, and why Rust differs

C has two forms of "if": the statement, and `cond ? a : b` for when you need a value. With the
statement you first declare the variable and then fill it in, and it's easy to miss a branch:

```c
int postage(int weight) {
    int p;
    if (weight < 2) p = 4;
    else if (weight < 10) p = 9;
    return p;                     // weight 20: p was never set
}
```

If `if` has a value, every branch *must* supply one, or it doesn't compile. The variable also
doesn't need `mut`, since it's set only once. Rust took this from functional languages such as ML,
where everything is an expression. The price is the rule about the last line without a semicolon,
which takes some getting used to.
