# What a slice is made of

A `&String` is 8 bytes, an address. And a `&str`?

```rust
fn main() {
    println!("{}", size_of::<&String>()); // 8
    println!("{}", size_of::<&str>()); // 16
    println!("{}", size_of::<&[i32]>()); // 16
}
```

Twice as much, because there are two things in it: the address, **and the length**.

```text
date: String          heap
┌─────────────┐       ┌───┬───┬───┬───┬───┬───┬───┬───┬───┬───┐
│ where   ────┼──────►│ 2 │ 0 │ 2 │ 6 │ - │ 1 │ 2 │ - │ 2 │ 4 │
│ length  10  │       └───┴───┴───┴───┴───┴───┴───┴───┴───┴───┘
│ room    10  │         ▲                   ▲
└─────────────┘         │                   │
                        │                   │
year: &str              │   month: &str     │
┌─────────────┐         │   ┌─────────────┐ │
│ where   ────┼─────────┘   │ where   ────┼─┘
│ length  4   │             │ length  2   │
└─────────────┘             └─────────────┘
```

**Why does it need the length?** An `i32` always has 4 bytes, so for a `&i32` the address says it all.
A `String` stores its own length, so the address is enough for a `&String`, too. But a *part* can
have any length, and nothing in the letters says where it ends. So the reference has to know.

And look where the arrows go: straight to the letters, not to `date`. That's one step fewer than with
a `&String`. There's no *room* in it, because a view can't grow.

## What is `date[0..4]`, without the `&`?

Coming from C, you might expect an address. But `[]` always means the thing itself:

- `amounts[0]` is a number. It's small and has a fixed size, so it's simply copied out.
- `date[0..4]` is the four letters themselves. Their type is `str`, without `&`. How many letters
  that is can change from run to run, so no variable can hold them:

```rust,compile_fail
fn main() {
    let date = String::from("2026-12-24");
    let year = date[0..4]; // error: the size for values of type `str` cannot be known
    println!("{year}");
}
```

With `&date[0..4]` you lend them instead. That makes a new address and length, and copies no
letters. Read it as "a reference to the part 0 to 4 of `date`". If `date` is a reference itself, the
square brackets follow it first, as always: `&date[0..4]` is `&(*date)[0..4]`.

For comparing you don't need a variable, so there it works without: `date[0..4] == other[0..4]`. Just
keep both sides alike.

## `&String` becomes `&str` by itself

If a function wants a `&str` and you give it a `&String`, Rust makes the view of the whole text for
you: it reads *where* and *length* and passes those on. The same happens from an array to `&[i32]`.
It doesn't work the other way round. A `&str` can't become a `&String`, since there may be no `String`
anywhere.

## Why Rust does it this way

C keeps no length. By agreement, a text ends at a hidden zero, and everybody has to remember it:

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

`printf` prints until it happens to meet a zero, perhaps far into something else. A `&str` can't run
on like that. And it can point into the *middle* of a text, where there is no zero, without copying
the part first.

> **Curious?** So is a `&str` slower to pass on, with 16 bytes instead of 8? Hardly. And `len()`
> only has to read a number, while C's `strlen` counts all the letters every time.
