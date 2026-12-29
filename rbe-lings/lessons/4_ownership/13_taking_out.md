# You can't move a value out of a reference

`*p` gives you the number that `p` points to. Does that work for a `String`, too?

```rust,compile_fail
fn main() {
    let order = String::from("Tea");
    let r = &order;
    let mine = *r; // error: cannot move out of `*r` which is behind a shared reference
    println!("{mine}");
}
```

No. "Cannot move out of ... behind a shared reference" is a message you'll see often. ("Shared reference"
is Rust's name for a `&`.) It follows from two things you know:

- `let mine = *r;` doesn't copy a `String`, it *moves* it. So `mine` would be the new owner.
- But `r` only borrows the `String`. The owner is `order`, and it stays the owner.

If Rust allowed this, `order` and `mine` would have the same data address, and both would free the same
text. For a number that's no problem: it's simply copied.

The same goes for a part of something you've borrowed:

```rust,compile_fail
fn first(names: &(String, String)) -> String {
    names.0 // error: cannot move out of `names.0`
}
# fn main() {}
```

## What to do instead

**1. Use it through the reference.** Usually you don't need to own the value. `names.0.len()` works, and
so does `let name = &names.0;`.

**2. Clone it**, if you really need a `String` of your own:

```rust
fn first(names: &(String, String)) -> String {
    names.0.clone()
}

fn main() {
    let names = (String::from("Ann"), String::from("Ben"));
    println!("{} {}", first(&names), names.0);
}
```

**3. Put another value in its place.** If you have a `&mut`, you can move the value out, as long as you
leave another one there. `std::mem::take` leaves an empty one:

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

This doesn't copy any letters. `old` gets the data address, length and capacity that `log` had, and `log`
becomes an empty text. With `std::mem::replace(log, new)` you choose the new value yourself.

**Why do you have to leave something there?** Because the owner will go on using the variable, so there
always has to be a valid value in it.

> **Curious?** If you *own* a tuple, you can move a part out of it: `let first = names.0;`. After that you
> can still use `names.1`, but not `names` as a whole. The compiler keeps track of each part.
