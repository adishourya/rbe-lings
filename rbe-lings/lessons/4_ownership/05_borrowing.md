# Borrowing: `&`

With `&` you let a function use a value without giving it away:

```rust
fn print_loud(text: &String) {
    println!("{}!", text.to_uppercase());
} // only the borrow ends here

fn main() {
    let order = String::from("Tea");
    print_loud(&order);
    println!("{order}"); // still ours
}
```

- `text: &String` means: this function only wants to read a `String`. It doesn't become the owner.
- `print_loud(&order)` means: use `order`, but it stays mine.

`&order` makes a **reference** to `order`. We say that `text` **borrows** `order`. A reference is an
address: here it's the address of the variable `order`. So the text isn't copied, however long it is.
And since `text` isn't the owner, nothing is dropped at the end of `print_loud`.

You can have many references to one value at the same time:

```rust
fn main() {
    let order = String::from("Tea");
    let a = &order;
    let b = &order;
    println!("{a} {b} {order}");
}
```

Through a `&` reference you can only read. `text.push_str("...")` inside `print_loud` wouldn't compile.

**Should my function borrow or take ownership?** Borrow, unless it has to keep the value. That's right
nine times out of ten.

> **In C** this is a pointer, and you write `&order` there too. But a C pointer can be `NULL`, or can
> point to memory that was freed long ago. A Rust reference always points to a valid value. The
> compiler checks that.

> **Curious?** Why was there a `&` in `letter.push_str(&name)`? Because `push_str` only reads `name`
> and copies its letters. It doesn't need to own `name`.
