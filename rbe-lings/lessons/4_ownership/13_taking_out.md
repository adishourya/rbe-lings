# You can't take out what's only lent

`*p` gives you the number at an address. Does that work with a `String`?

```rust,compile_fail
fn main() {
    let order = String::from("Tea");
    let r = &order;
    let mine = *r; // error: cannot move out of `*r` which is behind a shared reference
    println!("{mine}");
}
```

"Cannot move out of ... behind a reference": you'll meet this message often. It joins two things you
know:

- A `String` isn't copied, it *moves*.
- What moves has a new owner. But `order` still owns it. It was only lent to you.

If Rust allowed this, `order` and `mine` would clean up the same letters. With a number there's
nothing to clean up, so `*p` simply copies it.

It's the same with a part of something you were lent:

```rust,compile_fail
fn first(names: &(String, String)) -> String {
    names.0 // error: cannot move out of `names.0`
}
# fn main() {}
```

## What to do instead

**1. Keep it lent.** Most of the time you don't need to own it. `names.0.len()` works, and so does
`let name = &names.0;`.

**2. Make a copy**, if you really need one of your own:

```rust
fn first(names: &(String, String)) -> String {
    names.0.clone()
}

fn main() {
    let names = (String::from("Ann"), String::from("Ben"));
    println!("{} {}", first(&names), names.0);
}
```

**3. Swap something in.** With a `&mut` you may take the value, if you leave another one in its place.
`std::mem::take` leaves an empty one:

```rust
fn collect(log: &mut String) -> String {
    std::mem::take(log)
}

fn main() {
    let mut log = String::from("tea, cake");
    let old = collect(&mut log);
    println!("[{old}] [{log}]"); // [tea, cake] []
}
```

No letters are copied here. Only the 24 bytes change places. With `std::mem::replace(log, new)` you
choose what stays behind.

**Why so strict?** Whoever lent you something will go on using it. There must always be a real value
in that place, never a hole.

> **Curious?** From something you *own* you may take a part: `let first = names.0;`. Then `names.1` is
> still usable, but `names` as a whole isn't. Rust keeps track of the pieces.
