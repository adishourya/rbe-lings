# Going to the address: `*`

`&` gives you the address of a value. `*` goes the other way, from the address to the value:

```rust
fn main() {
    let price = 350;
    let p = &price;
    let twice = *p * 2; // the number at that address, times 2
    println!("{twice}"); // 700
}
```

It's called *dereferencing*.

## Point elsewhere, or change what's there?

These two look alike and do very different things. Everybody mixes them up at first.

**Point elsewhere.** The *variable* gets a new address. The prices stay as they are:

```rust
fn main() {
    let tea = 350;
    let cake = 405;
    let mut p = &tea;
    println!("{p}"); // 350
    p = &cake;
    println!("{p} {tea}"); // 405 350
}
```

**Change what's there.** The address stays, and the number *at* it changes:

```rust
fn main() {
    let mut tea = 350;
    let p = &mut tea;
    *p = 380;
    println!("{tea}"); // 380
}
```

So `mut` can stand in two places, and each time it's about something else:

| | may point elsewhere | may change the value there |
|---|---|---|
| `let p = &tea;` | no | no |
| `let mut p = &tea;` | yes | no |
| `let p = &mut tea;` | no | yes |
| `let mut p = &mut tea;` | yes | yes |

You'll need the first and the third nearly all the time.

## Replacing a whole value

`*` isn't only for numbers. With `*order = ...` you put a whole new value in the place:

```rust
fn start_again(order: &mut String) {
    *order = String::from("Water"); // the old text is cleaned up
}

fn main() {
    let mut order = String::from("Tea");
    start_again(&mut order);
    println!("{order}"); // Water
}
```

> **In C** it's the same: `p = &cake` points elsewhere, `*p = 380` changes the value. But C lets you
> forget the `*`. `p = 380` gives you a pointer to place number 380, with a warning at best. In Rust
> the types don't fit, so it doesn't compile.

> **In Python** `x = ...` in a function always means "point elsewhere". That's why it can't change
> the caller's number, and why `*p = ...` has no counterpart there.
