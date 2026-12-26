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

## Does `let b = a` copy the letters?

That depends on what `a` is:

```rust
fn main() {
    let a = "tea"; // &str
    let b = a; // copies the address and the length; both can be used
    println!("{a} {b}");

    let c = String::from("tea");
    let d = c; // copies address, length and room, and `c` can't be used any more
    let e = d.clone(); // only this copies the letters
    println!("{d} {e}");
}
```

Lending something twice is no problem, so a `&` may be copied freely. Owning it twice is one.

## `push_str("!")` or `push_str(&"!")`?

The first. `"!"` is a `&str` already, so `&"!"` is a reference to a reference. It works, because Rust
follows both, but clippy may point it out. You need the `&` for a `String`: `push_str(&name)`.

## Should I ask for `&str` or `&String`?

`&str`. It takes both, and texts in quotes. And `&String` lets you do hardly anything more: to
grow the text you'd need `&mut String` anyway. It's the same with `&[i32]` for lists.

## I passed my `&mut` on. Why can I still use it?

```rust
fn add_line(log: &mut String) {
    log.push_str("tea\n");
}

fn add_two(log: &mut String) {
    add_line(log); // no `&mut` here: `log` is one already
    add_line(log); // and we still have it
}

fn main() {
    let mut log = String::new();
    add_two(&mut log);
    print!("{log}");
}
```

There may be only one `&mut` at a time, so it can't be copied. But you can lend on what was lent to
you, and Rust does that by itself when you call a function. While `add_line` runs, you can't use
`log`, and afterwards it's yours again.

## Where does it go on?

- **Chapter 12, lifetimes:** how long a reference may be used, and how to say so.
- **Chapter 14:** `Box`, an address that *owns* what it points to, and `Rc`, for several owners.
- **Chapter 16:** raw pointers, like those in C, and when you need them.
