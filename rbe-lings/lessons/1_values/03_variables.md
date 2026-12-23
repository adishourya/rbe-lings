# Variables

A variable gives a value a name. `let` makes one, and `{}` in the text is a gap where a value goes:

```rust
fn main() {
    let price = 4;
    let tip = 1;
    println!("Price: {}", price);
    println!("Together: {}", price + tip);
    println!("Price: {price}"); // the same, with the name in the gap
}
```

The short form `{price}` takes only a name. For anything longer, like `price + tip`, leave the gap
empty and put it after the comma.

## They don't change, unless you say so

```rust,compile_fail
fn main() {
    let spent = 4;
    spent = spent + 3; // error: cannot assign twice to immutable variable `spent`
    println!("{spent}");
}
```

Write `let mut` (for *mutable*, changeable) if it should change:

```rust
fn main() {
    let mut spent = 4;
    spent = spent + 3;
    spent += 2; // short for: spent = spent + 2
    println!("{spent}"); // 9
}
```

**Why this way round?** Most variables never change. When you read `let price = 4;` in a long
program, you know it's still 4 at the bottom, without checking every line between. And where you
see `mut`, you know to look out.

> **In C** and Python it's the other way round: everything may change. C has `const` for the
> opposite, but you have to think of it, so people often don't.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    int prices[3] = {350, 405, 120};
    int total;                       // no value yet
    for (int i = 0; i < 3; i++)
        total += prices[i];          // adds to whatever is there
    printf("%d\n", total);
}
# #include <stdio.h>
```

`total` starts with whatever happened to be in memory. If that's 0, all is well, so the program
works on Monday and not on Tuesday. In Rust, a variable must have a value before you use it, or it
doesn't compile.
