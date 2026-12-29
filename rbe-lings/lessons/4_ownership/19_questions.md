# Questions people ask about references

There's nothing new to learn here. Read the ones you've been wondering about.

## Can a reference point to nothing?

No. Rust has no `NULL`, and you can't use a reference before it points to a value. If there may be no value,
you use another type, `Option`. It comes in chapter 6.

## What does `p + 1` do?

In C it gives you the address of the next item. In Rust it follows the reference, and adds 1 to the number:

```rust
fn main() {
    let cents = 350;
    let p = &cents;
    println!("{}", p + 1); // 351
}
```

To get the next item, use its position (`amounts[i + 1]`) or a loop. For the rare cases that need it, Rust
can calculate with addresses, too. That's in chapter 16.

## What if a position is too big?

The program stops, and tells you where:

```text
index out of bounds: the len is 3 but the index is 7
```

C would simply read whatever is in memory there. That may go unnoticed for years, or show somebody
else's password. Rust can check it because a slice stores its length.

## Why can't I write `text[0]`?

```rust,compile_fail
fn main() {
    let shop = String::from("Émile");
    println!("{}", shop[0]); // error: the type `str` cannot be indexed by an integer
}
```

It isn't clear what you'd get. The first *byte* is only half of the `É`. And letters take different
numbers of bytes, so Rust can't find a letter just by its position. So you have to say which one you mean.
Chapter 7 shows how to go through a text letter by letter.

## Is a reference slower than the value itself?

Following an address takes a moment. For a long text that's nothing compared with copying it. For a
single number it's the other way round: the address is bigger than the number. So pass an `i32` as it is,
and borrow what's big or can't be copied.

## Does `&` put something on the heap?

No. The value stays where it is, and you get its address. A reference can point to a variable on the stack
(`&price`), to letters on the heap (a slice of a `String`), or to text in the program itself (a text in
double quotes).

## What if the owner moves while there's a reference?

That doesn't compile. After the move the `String` has a new variable address, so the reference would store
the wrong one:

```rust,compile_fail
fn main() {
    let order = String::from("Tea");
    let look = &order;
    let new_owner = order; // error: cannot move out of `order` because it is borrowed
    println!("{look} {new_owner}");
}
```

## Can there be a reference to a reference?

Yes: `&&i32`. You rarely write one on purpose, but you'll get one now and then, for instance in a loop. A
dot and printing follow both. To get the number, write `**p`.

## `push_str("!")` or `push_str(&"!")`?

The first. `"!"` is a `&str` already, so `&"!"` is a reference to a reference. It works, because Rust
follows both, but clippy may complain. For a `String` you do need the `&`: `push_str(&name)`.

## Should a parameter be `&str` or `&String`?

`&str`. Then you can pass a `String`, a slice, or a text in double quotes. And a `&String` has hardly any
advantage: to let the text grow, you'd need a `&mut String` anyway. For lists it's the same with `&[i32]`.

## Where does it go on?

- **Chapter 12, lifetimes:** how long you can use a reference, and how to write that down.
- **Chapter 14:** `Box`, a pointer that owns its value, and `Rc`, for several owners.
- **Chapter 16:** raw pointers, like the ones in C, and when you need them.
