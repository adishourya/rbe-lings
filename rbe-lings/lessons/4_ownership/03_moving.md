# Giving a value away

What if a second variable gets the same `String`?

```rust,compile_fail
fn main() {
    let mine = String::from("Tea");
    let yours = mine;
    println!("{yours}");
    println!("{mine}"); // error: borrow of moved value: `mine`
}
```

Copying a variable copies only "where, how long, how much room", not the letters. So now two
variables would point to the same letters, and both would clean them up at the end. Twice!

Rust solves this by saying there's still **one** owner. The value **moves** from `mine` to `yours`.
After that `mine` is empty, and the compiler won't let you use it.

In Python both names would simply share one text. It can do that because it keeps count of who's
still using it.

## If you want two

`clone` makes a real second copy, letters included:

```rust
fn main() {
    let mine = String::from("Tea");
    let yours = mine.clone();
    println!("{mine} {yours}");
}
```

**Why doesn't Rust do that by itself?** For three letters it wouldn't matter. For a text of 100 MB
it would, and you'd never see it. In Rust, expensive things are visible in the code.

## Numbers don't move

```rust
fn main() {
    let a = 5;
    let b = a;
    println!("{a} {b}"); // fine
}
```

A number has nothing on the heap, so nothing needs cleaning up, and a copy costs nothing. All
numbers, `bool` and `char` work like this. Rust calls these types `Copy`. So do tuples and arrays,
if they contain only such values.

## The usual mistake in C

```c,wrong
int main(void) {
    char *order = strdup("green tea");
    char *same = order;        // copies the address, not the text
    free(order);               // done with it
    printf("%s\n", same);      // reads what's been given back
    free(same);                // and gives it back again
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

Two mistakes with names of their own: *use after free* and *double free*. Google found in 2020 that
about 70 percent of the serious security bugs in the Chrome browser were memory mistakes, and half
of those were use after free. In Rust, `let same = order;` moves, and the line that uses `order`
after it doesn't compile.
