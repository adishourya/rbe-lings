# What's inside a reference?

In C, a pointer is an address and nothing else. So how can `year.len()` work, if `year` is only a
view of someone else's letters? Because a `&str` is more than an address:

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

You can ask how many bytes each takes. The type goes between `::<` and `>`:

```rust
fn main() {
    println!("{}", size_of::<i32>()); // 4: the number itself
    println!("{}", size_of::<&i32>()); // 8: an address
    println!("{}", size_of::<&String>()); // 8: an address, too
    println!("{}", size_of::<&str>()); // 16: an address and a length
    println!("{}", size_of::<&[i32]>()); // 16: the same
    println!("{}", size_of::<String>()); // 24: address, length, room
}
```

(An address takes 8 bytes on nearly every computer today.)

An `i32` always has 4 bytes, so for a `&i32` the address says it all. A `String` stores its own
length, so `&String` needs only the address, too. But a *part* of a text can have any length, and
nothing in the letters says where the part ends. So the reference has to know.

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
letters. So read it as "a reference to the part 0 to 4 of `date`".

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
