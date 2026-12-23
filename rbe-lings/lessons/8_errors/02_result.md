# It worked, or here's why not: `Result`

`Option` says that something is missing. Often you also want to know *why*. For that there's a
second enum that's built in:

```rust,ignore
enum Result<T, E> {
    Ok(T), // it worked, and here's the value
    Err(E), // it didn't, and here's the reason
}
```

Turning text into a number is the typical case. `parse` gives you a `Result`:

```rust
fn main() {
    let input = "350";
    let result: Result<i32, _> = input.parse();
    match result {
        Ok(cents) => println!("{}", cents + 1), // 351
        Err(e) => println!("not a number: {e}"),
    }

    if let Err(e) = "abc".parse::<i32>() {
        println!("{e}"); // invalid digit found in string
    }
}
```

`parse` can make many types, so you have to say which: in the type of the variable, or as
`::<i32>`. The `_` means "work that one out yourself".

In chapter 1 there was a promise: a conversion that tells you if a number doesn't fit. Here it is:

```rust
fn main() {
    let big = 300;
    let small: Result<u8, _> = big.try_into();
    println!("{:?}", small.is_err()); // true
    println!("{}", big as u8); // 44: `as` just cuts it off
}
```

If you call a function that gives a `Result` and ignore it, the compiler warns:
`unused Result that must be used`.

> **In Python** such a function throws an *exception*. You can't see from its first line that it
> might, and if you forget to catch it, it goes up to somebody else. In Rust, "this can fail" is
> part of the type.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    int cents = atoi("abc");      // 0
    int other = atoi("12abc");    // 12
    printf("%d %d %d\n", cents, other, atoi("0"));
}
# #include <stdio.h>
# #include <stdlib.h>
```

`atoi` can't tell you that "abc" isn't a number: it says 0, the same as for "0". A shop that reads
prices like this gives things away for free. C has `strtol`, which can report it, in three separate
places that you have to check yourself.
