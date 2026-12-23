# Lending it to be changed: `&mut`

With `&` a function can only look. With `&mut` it may change your value, and you keep it:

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

You say `mut` in three places: the variable may change, the call allows it, and the function asks
for it. That looks like a lot, but it means you can see in `main` which calls may change something.
In Python, any function could change the list you give it, without a word.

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

`cents` is the address, and `*cents` is the number at that address. So the `*` means "go there".
With a dot, as in `order.push_str(...)`, Rust goes there by itself, so you'll need `*` mostly with
numbers.

> **In C** it's the same `*`, and you have to write it for structures too (or `->`). C doesn't show
> you at the call whether a function changes what the pointer points to.
