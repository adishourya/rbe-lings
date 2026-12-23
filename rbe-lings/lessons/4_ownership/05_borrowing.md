# Lending: `&`

`&` lends a value without giving it away:

```rust
fn print_loud(text: &String) {
    println!("{}!", text.to_uppercase());
} // only the loan ends here

fn main() {
    let order = String::from("Tea");
    print_loud(&order);
    println!("{order}"); // still ours
}
```

- `&String` in the function says: "I only want to look."
- `&order` in the call says: "Here, but I want it back."

Such a loan is called a **reference**, and using one is called **borrowing**. The function gets the
address of `order`, so nothing is copied, however long the text is. And since it doesn't own the
text, it doesn't clean it up.

You may lend a value as often as you like, also several times at once:

```rust
fn main() {
    let order = String::from("Tea");
    let a = &order;
    let b = &order;
    println!("{a} {b} {order}");
}
```

Whoever borrows with `&` can only look. `text.push_str("...")` in `print_loud` wouldn't compile.

**Which one do I choose?** Borrow unless the function has to keep the value. That's right nine
times out of ten.

> **In C** this is a pointer, written `&order` as well. But a C pointer may point to nothing
> (`NULL`), or to something that was cleaned up long ago. A Rust reference always points to a real
> value. The compiler proves it.

> **Curious?** Why did `letter.push_str(&name)` have a `&`? Now you know: `push_str` only wants to
> look at `name` and copy its letters.
