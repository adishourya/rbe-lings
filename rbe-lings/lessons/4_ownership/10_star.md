# Following a reference: `*`

`&` takes a value and gives you its address. `*` does the opposite: it takes a reference and gives you
the value at that address.

```rust
fn main() {
    let price = 350;
    let p = &price;
    let twice = *p * 2; // the number at that address, times 2
    println!("{twice}"); // 700
}
```

This is called *dereferencing*, or **following** the reference.

## `p = ...` or `*p = ...`?

They look alike, but they change different things. Nearly everybody mixes them up at first.

**`p = ...` changes the reference.** `p` gets another data address, so now it points to something else.
`tea` and `cake` stay as they are:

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

**`*p = ...` changes the value it points to.** `p` keeps its data address, and the number at that address
changes:

```rust
fn main() {
    let mut tea = 350;
    let p = &mut tea;
    *p = 380;
    println!("{tea}"); // 380
}
```

So `mut` can be in two places, and means something different in each:

| | can you write `p = ...`? | can you write `*p = ...`? |
|---|---|---|
| `let p = &tea;` | no | no |
| `let mut p = &tea;` | yes | no |
| `let p = &mut tea;` | no | yes |
| `let mut p = &mut tea;` | yes | yes |

You'll need the first and the third nearly all the time.

## Replacing a whole `String`

`*` isn't only for numbers. `*order = ...` replaces the whole value that `order` points to:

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

> **In C** it's the same: `p = &cake` changes the pointer, `*p = 380` changes the value. But if you forget
> the `*`, C may only warn you: `p = 380` makes `p` point to address 380. In Rust that doesn't compile,
> because the types don't match.

> **In Python** `x = ...` inside a function only makes `x` refer to something else. So a function can't
> change the caller's number, and Python has nothing like `*p = ...`.
