# What a move really does

```rust
fn main() {
    let s = String::from("Hello!");
    println!("{:p} {:p}", &s, s.as_ptr());

    let moved = s;
    println!("{:p} {:p}", &moved, moved.as_ptr());
}
```

It looks as if only the name had changed. But one run printed this:

```text
0x7ffe52f12d00  0x5b34773afd50
0x7ffe52f12da0  0x5b34773afd50
```

The first address has changed, and the second hasn't. They answer two different questions:

- `&s` is where the **variable** is: 24 bytes with *where*, *length* and *room*.
- `s.as_ptr()` is where the **letters** are. It's the *where* inside those 24 bytes.

```text
stack                                heap
s         ┌─────────────────┐
...2d00   │ where, 6, 6     │───┐    ┌─────────────┐
          └─────────────────┘   ├───►│ H e l l o ! │
moved     ┌─────────────────┐   │    └─────────────┘
...2da0   │ where, 6, 6     │───┘    ...fd50
          └─────────────────┘
```

So `let moved = s;` isn't a new name for the old thing. It makes a **second variable** with a place of
its own, and copies the 24 bytes there. The letters are neither copied nor moved.

## What happens to the old one?

Nothing! Its 24 bytes aren't wiped, and may well still be there. But the compiler won't let you use
`s` any more, and it won't clean up through `s` either. That's the whole difference between a move and
a copy:

| | bytes copied | the old variable |
|---|---|---|
| `i32`, `&String` | 4, 8 | still usable |
| `String` | 24 | the compiler refuses it |

It costs nothing while the program runs. The compiler simply keeps a list of what has moved.

## C does the same

```c,quiet
struct text { char *where; int length; };

int main(void) {
    char letters[] = "Hello!";
    struct text a = { letters, 6 };
    struct text b = a;                            // copies the struct
    printf("%d\n", &a == &b);                     // 0: two variables
    printf("%d\n", a.where == b.where);           // 1: the same letters
}
# #include <stdio.h>
```

But in C you may go on using both, and nobody knows which one should call `free`.

## Why not leave it where it is?

Often it has to go somewhere else. The variables of a function are gone when it returns, so a `String`
that it gives back needs a new place, in the caller. Rust has one rule for all these cases: **a move
may change the place of the variable, and never the place of what's on its heap.**

*May*, because the compiler can save itself the copy if nobody notices. So look at addresses to
understand, but never rely on them.

## How to prove it

`{:p}` prints an address, and `format!` gives it to you as a text. So you can write down the evidence
before the move, and compare afterwards:

```rust
fn main() {
    let s = String::from("Hello!");
    let before = format!("{:p}", s.as_ptr());
    let moved = s;
    println!("{}", before == format!("{:p}", moved.as_ptr())); // true
}
```

`before` is a text of its own. It borrows nothing, so `s` can move.

> **Footgun** In a function with `text: &String`, `text` *is* the address already. So write
> `format!("{:p}", text)`. With `&text` you'd get the place of the parameter.
