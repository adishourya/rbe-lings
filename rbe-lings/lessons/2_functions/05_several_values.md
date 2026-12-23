# Several values together

## Tuples: a few values, each with its own meaning

A function gives back one thing. If you need two, wrap them in parentheses:

```rust
fn split(cents: i32, people: i32) -> (i32, i32) {
    (cents / people, cents % people)
}

fn main() {
    let (each, rest) = split(4300, 3); // take it apart into two variables
    println!("{each} {rest}"); // 1433 1

    let pair = split(4300, 3);
    println!("{}", pair.0); // or by position, from 0
}
```

## Arrays: many values of the same type

```rust
fn main() {
    let week = [350, 0, 1200, 480]; // the type is [i32; 4]: four of them
    println!("{}", week[2]); // 1200: positions count from 0
    println!("{}", week.len()); // 4

    let mut total = 0;
    for cents in week {
        total += cents;
    }
    println!("{total}"); // 2030
}
```

`{}` can't print a whole array, because it wouldn't know how you'd like it to look. `{:?}` prints
anything in a plain form meant for programmers: `println!("{:?}", week)` gives
`[350, 0, 1200, 480]`.

With `let mut` you can change one: `week[1] = 250;`. But an array never gets longer.

## A position that doesn't exist

If you ask for `week[9]`, the program stops with a message:

```text
index out of bounds: the len is 4 but the index is 9
```

Stopping like this is called a *panic*.

> **Curious?** How do I make a list that grows, like Python's? That's a `Vec`, in chapter 7. It's
> built on the next big idea, ownership, so we do that first.

## The usual mistake in C

```c,wrong
int main(void) {
    int secret = 4411;
    int week[7] = {350, 0, 1200, 480, 0, 950, 700};
    int day = 9;                   // typed in by a visitor
    printf("%d\n", week[day]);     // nobody checks
    printf("(%d)\n", secret);
}
# #include <stdio.h>
```

You get whatever is in memory there. In 2014 the Heartbleed bug worked this way: a web server
believed a visitor who said "send my 5 letters back, they're 64,000 long", and sent along passwords
from its memory. Rust checks each position. That costs almost nothing, and the compiler often sees
that it isn't needed.
