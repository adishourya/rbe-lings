# Text, characters, true and false

Three more basic types:

```rust
fn main() {
    let shop = "Café Luna"; // text, in double quotes
    let size: char = 'L'; // one character, in single quotes
    let open: bool = true; // true or false
    println!("{shop} {size} {open}");
}
```

Single and double quotes are different things in Rust. In Python they're the same.

Inside a text, a backslash starts something special: `\n` is a new line, `\"` a double quote, and
`\\` a backslash.

Comparing gives a `bool`: `==` (equal), `!=` (not equal), `<`, `<=`, `>`, `>=`. Combine them with
`&&` (and), `||` (or) and `!` (not):

```rust
fn main() {
    let cents = 850;
    let is_cheap = cents < 1000;
    let is_free = cents == 0;
    println!("{}", is_cheap && !is_free); // true
}
```

> **Curious?** You may see the type of a text written as `&str`, with a `&`. That sign means the
> variable doesn't hold the text itself but only knows where it is. Chapter 4 is all about that.
> Until then, "text in double quotes" is all you need.

> **In C** a `char` is one byte, so it holds an English letter but not `é`. A Rust `char` holds any
> character, `é`, `中` and `🦀` included.

## The usual mistake in C

```c,wrong
int main(void) {
    char size[3] = {'t', 'e', 'a'};      // a text in C needs a zero byte at the end
    printf("%zu\n", strlen(size));       // so where does this one end?
}
# #include <stdio.h>
# #include <string.h>
```

`strlen` counts until it finds a zero, and runs on into whatever comes next in memory. A Rust text
knows its length.
