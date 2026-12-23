# Mixing number types

Rust never turns one number type into another by itself:

```rust,compile_fail
fn main() {
    let cents = 1050;
    let euros = cents / 100.0; // error: cannot divide `{integer}` by `{float}`
    println!("{euros}");
}
```

You say it with `as`:

```rust
fn main() {
    let cents = 1050;
    let euros = cents as f64 / 100.0;
    println!("{euros}"); // 10.5
}
```

`as` always gives you *something*, so watch out when the new type is smaller. Bits that don't fit
are cut off: a variable that holds 300 becomes 44 with `as u8`. Going to a larger type is safe.

## What if a number gets too big?

A `u8` stops at 255. If a calculation goes past the end of its type, your program stops with a
clear message while you're developing:

```text
attempt to add with overflow
```

In the final, optimised build it wraps around to 0 instead, because checking every sum costs time.
You can have either behaviour everywhere if you ask for it.

> **Footgun** In C, going past the end of an `int` is *undefined behaviour*: the compiler may
> assume it never happens, and has even removed people's safety checks because of that. In Rust the
> outcome is always one of the two above.

> **Footgun** In 1996 the rocket Ariane 5 was lost 40 seconds after launch. Its software put a
> large decimal number into a 16-bit whole number, and it didn't fit. Having to write a conversion
> doesn't make it right, but it does show you the place to think about.

> **Curious?** Is there a conversion that tells you if it doesn't fit? Yes, `try_into`. Its answer
> is either a number or an error, and you'll learn to handle that in the chapter on errors.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    int balance = -1;
    unsigned int price = 1;
    if (balance > price)          // -1 becomes 4294967295 first
        printf("you can afford it\n");

    short height = 40000;         // too large, so it's cut off
    printf("%d\n", height);       // -25536
}
# #include <stdio.h>
```

C converts numbers silently, in both places. In Rust, comparing an `i32` with a `u32` doesn't
compile, and 40000 for an `i16` doesn't either.
