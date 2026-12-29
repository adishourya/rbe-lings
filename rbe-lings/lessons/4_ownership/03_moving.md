# Moving a value to a new owner

What happens if you assign a `String` to a second variable?

```rust,compile_fail
fn main() {
    let mine = String::from("Tea");
    let yours = mine;
    println!("{yours}");
    println!("{mine}"); // error: borrow of moved value: `mine`
}
```

`let yours = mine;` copies what's stored in the variable: the data address, the length and the
capacity. It doesn't copy the text on the heap. Now both variables would have the same data address,
and at the end of `main` both would free the same text. Freeing memory twice is a bug.

So Rust keeps to the rule of **one** owner. The `String` **moves** from `mine` to `yours`, and from then
on the compiler doesn't let you use `mine`.

In Python both names would share one text. Python can allow that because it counts how many names use
each value.

## If you want two texts

`clone` makes a second `String` with its own copy of the text:

```rust
fn main() {
    let mine = String::from("Tea");
    let yours = mine.clone();
    println!("{mine} {yours}");
}
```

**Why doesn't Rust clone for you?** For three letters it wouldn't matter. For a text of 100 MB it would,
and you couldn't tell from the code. In Rust you can see where a big copy is made: there's a `clone`.

## Numbers are copied, not moved

```rust
fn main() {
    let a = 5;
    let b = a;
    println!("{a} {b}"); // fine
}
```

A number is stored in the variable itself. It has nothing on the heap, so there's nothing to free
twice, and copying it is cheap. All number types, `bool` and `char` work like this. Rust calls such
types `Copy`. A tuple or an array is `Copy` too, if everything in it is.

## The usual mistake in C

```c,wrong
int main(void) {
    char *order = strdup("green tea");
    char *same = order;        // copies the data address, not the text
    free(order);               // done with it
    printf("%s\n", same);      // reads what's been given back
    free(same);                // and gives it back again
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

There are two mistakes here, and both have a name: *use after free* and *double free*. Google found in
2020 that about 70 percent of the serious security bugs in the Chrome browser were memory mistakes,
and half of those were use after free. In Rust, `let same = order;` moves the `String`, and using
`order` after that doesn't compile.
