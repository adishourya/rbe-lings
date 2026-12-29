# Borrowing to change: `&mut`

Through `&` a function can only read a value. Through `&mut` it can also change it, and you're still
the owner:

```rust
fn add_cake(order: &mut String) {
    order.push_str(" and cake");
}

fn main() {
    let mut order = String::from("Tea");
    add_cake(&mut order);
    println!("{order}"); // Tea and cake
}
```

You write `mut` in three places:

- `let mut order`: the variable can be changed.
- `add_cake(&mut order)`: this call may change it.
- `order: &mut String`: the function wants to change it.

That looks like a lot. But it means that in `main` you can see which calls may change something. In
Python any function can change the list you pass to it, and the call doesn't show it.

## Changing a number

```rust
fn add_tip(cents: &mut i32) {
    *cents += 100;
}

fn main() {
    let mut bill = 1250;
    add_tip(&mut bill);
    println!("{bill}"); // 1350
}
```

`cents` is a reference to `bill`, so it stores an address. `*cents` is the number at that address. So
`*cents += 100` changes `bill`.

With a method, as in `order.push_str(...)`, Rust follows the reference for you. So you'll need `*`
mostly with numbers.

> **In C** the `*` is the same, but you need it for structs too (or `->`). And a call like
> `add_tip(&bill)` doesn't show whether the function changes `bill` or only reads it.
