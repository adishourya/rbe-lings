# What a slice stores

A `&String` takes 8 bytes: one address. And a `&str`?

```rust
fn main() {
    println!("{}", size_of::<&String>()); // 8
    println!("{}", size_of::<&str>()); // 16
    println!("{}", size_of::<&[i32]>()); // 16
}
```

It takes twice as much, because it stores two things: a data address **and a length**.

```text
date: String           heap, at 0x900
┌───────────────┐      ┌───┬───┬───┬───┬───┬───┬───┬───┬───┬───┐
│ address 0x900 ┼─────►│ 2 │ 0 │ 2 │ 6 │ - │ 1 │ 2 │ - │ 2 │ 4 │
│ length  10    │      └───┴───┴───┴───┴───┴───┴───┴───┴───┴───┘
│ capacity 10   │        ▲                   ▲
└───────────────┘        │                   │
                         │                   │
year: &str               │  month: &str      │
┌───────────────┐        │  ┌───────────────┐│
│ address 0x900 ┼────────┘  │ address 0x905 ┼┘
│ length  4     │           │ length  2     │
└───────────────┘           └───────────────┘
```

**Why does it need the length?** An `i32` always has 4 bytes, so for a `&i32` the address is enough. A
`String` stores its own length, so the address is enough for a `&String`, too. But a part of a text can
have any length, and the letters don't say where it ends. So the slice has to store it.

Look at the arrows: **the data address of a slice is the address of its first letter**, not the variable
address of `date`. So `year` has the same data address as `date`, and that of `month` is 5 bytes further.
A slice has no capacity, because it can't grow.

## What is `date[0..4]` without the `&`?

If you know C, you might expect an address. But in Rust `[ ]` gives you the thing itself:

- `amounts[0]` is a number. It's copied.
- `date[0..4]` is the four letters themselves. Their type is `str`, without a `&`. The compiler can't know
  how many bytes a `str` takes, so you can't store one in a variable:

```rust,compile_fail
fn main() {
    let date = String::from("2026-12-24");
    let year = date[0..4]; // error: the size for values of type `str` cannot be known
    println!("{year}");
}
```

With `&date[0..4]` you get a reference to those letters: an address and a length. Read it as "a reference
to the part 0 to 4 of `date`".

If `date` is a reference itself, that works the same way, because `[ ]` follows it for you.

To compare two parts you don't need a variable, so there you can leave out the `&` on both sides:
`date[0..4] == other[0..4]`.

## Rust turns a `&String` into a `&str` for you

If a function wants a `&str` and you pass it a `&String`, Rust makes a slice of the whole text: it takes
the data address and the length out of the `String`. In the same way it turns a reference to an array
into a `&[i32]`.

It doesn't work the other way round. A `&str` can't become a `&String`, because there may be no `String`:
think of a text in double quotes.

## Why does Rust do it this way?

C doesn't store the length of a text. Instead, every text has to end with a zero byte, and you have to
remember to write it:

```c,wrong
int main(void) {
    char date[] = "2026-12-24";
    char day[2];
    day[0] = date[8];
    day[1] = date[9];
    printf("%s\n", day);   // where does it end? Nobody wrote a zero
}
# #include <stdio.h>
```

`printf` goes on until it finds a zero byte, even if that's far beyond your text. That can't happen with a
`&str`, since it stores its length. And a `&str` can be a part from the *middle* of a text, where there is
no zero byte, without copying it first.

> **Curious?** Is a `&str` slower to pass to a function, with 16 bytes instead of 8? Hardly. And `len()`
> only reads the stored number, while `strlen` in C counts all letters each time.
