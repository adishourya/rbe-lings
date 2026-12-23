# The same name again, and constants

You may use `let` twice with the same name. The second one makes a **new** variable that hides the
first. That's called *shadowing*:

```rust
fn main() {
    let price = 1999; // in cents
    let price = price as f64 / 100.0; // a new variable, in euros
    println!("{price}"); // 19.99
}
```

It's handy when a value goes through steps and you don't need the earlier ones. Compare it with
`mut`:

- `mut` changes the value in the same variable. The type stays the same.
- a second `let` makes a new variable. The type may differ, and the new one can't change by
  accident.

## Braces make a boundary

A variable lives until the closing brace of the block it was made in:

```rust
fn main() {
    let tip = 1;
    {
        let tip = 5; // hides the outer one, only in here
        println!("{tip}"); // 5
    }
    println!("{tip}"); // 1
}
```

In Python a variable made inside an `if` or a loop is still there afterwards. In Rust it's gone. In
chapter 4 that turns out to be very useful.

## Constants

For a value that's fixed for the whole program, use `const`. It stands outside `main`, in capitals,
and needs its type:

```rust
const VAT_PERCENT: i32 = 21;

fn main() {
    println!("{}", 1000 * VAT_PERCENT / 100); // 210
}
```

## The usual mistake in C

```c,wrong,quiet
#define SMALL 250
#define BOX SMALL + 50

int main(void) {
    printf("%d\n", BOX * 2);   // 350, not 600
}
# #include <stdio.h>
```

`#define` pastes text before the compiler looks, so this becomes `250 + 50 * 2`. A Rust constant is
a real value with a type.
