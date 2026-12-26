# Questions people ask about references

Nothing new to learn here. Read what you've been wondering about.

## Can a reference point to nothing?

No. There's no `NULL`, and you can't use one before you've given it something to point to. "Perhaps
there's nothing" is a type of its own, `Option`. It comes in chapter 6.

## What does `p + 1` do?

In C it goes to the next thing in memory. In Rust it follows the reference and adds to the number:

```rust
fn main() {
    let cents = 350;
    let p = &cents;
    println!("{}", p + 1); // 351
}
```

To get at the next thing, use a position (`amounts[i + 1]`) or a loop. Real pointer arithmetic
exists, for the rare cases that need it. That's in chapter 16.

## What if the position is too big?

Then the program stops, and says where:

```text
index out of bounds: the len is 3 but the index is 7
```

C would read whatever is there. That can go well for years, or show somebody else's password.
Stopping is annoying, but you find the mistake on the first day. Rust can only check this because a
slice knows its length.

## Why can't I write `text[0]`?

```rust,compile_fail
fn main() {
    let shop = String::from("Émile");
    println!("{}", shop[0]); // error: the type `str` cannot be indexed by an integer
}
```

What should it give you? The first *byte* is only half of the `É`. The first *letter* can't be found
by counting bytes, because letters differ in length. Rust doesn't guess, so you say what you mean.
How to go through a text by letters comes in chapter 7.

## Is a reference slower than the value?

Following an address takes a moment. For a long text that's nothing against copying it. For a single
number it's the other way round: the address is bigger than the number. So pass an `i32` as it is, and
lend what's big or can't be copied.

## Does `&` put something on the heap?

No. The value stays where it is, and you get its address. A reference can point to the stack
(`&price`), to the heap (a part of a `String`), or into the program itself (a text in quotes).

## What if the owner is moved while I'm looking?

That doesn't compile. Moving puts the 24 bytes in a new place, so your address would be out of date:

```rust,compile_fail
fn main() {
    let order = String::from("Tea");
    let look = &order;
    let new_owner = order; // error: cannot move out of `order` because it is borrowed
    println!("{look} {new_owner}");
}
```

## Can there be a reference to a reference?

Yes, `&&i32`. You rarely make one on purpose, but they turn up, in loops for instance. The dot and
printing go through both. For the number itself you write `**p`.

## `push_str("!")` or `push_str(&"!")`?

The first. `"!"` is a `&str` already, so `&"!"` is a reference to a reference. It works, because Rust
follows both, but clippy may point it out. You need the `&` for a `String`: `push_str(&name)`.

## Should I ask for `&str` or `&String`?

`&str`. It takes both, and texts in quotes. And `&String` lets you do hardly anything more: to
grow the text you'd need `&mut String` anyway. It's the same with `&[i32]` for lists.

## Where does it go on?

- **Chapter 12, lifetimes:** how long a reference may be used, and how to say so.
- **Chapter 14:** `Box`, an address that *owns* what it points to, and `Rc`, for several owners.
- **Chapter 16:** raw pointers, like those in C, and when you need them.
