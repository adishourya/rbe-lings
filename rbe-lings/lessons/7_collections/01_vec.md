# A list that grows: `Vec`

An array has a fixed length. A `Vec` (say "vec", from *vector*) grows as needed, like Python's
list:

```rust
fn main() {
    let mut amounts = vec![350, 405]; // or Vec::new() for an empty one
    amounts.push(120);
    println!("{amounts:?} {}", amounts.len()); // [350, 405, 120] 3
    println!("{}", amounts[0]); // 350
}
```

Its type is written `Vec<i32>`: "a `Vec` of `i32`". All its items have the same type. It keeps them
on the heap like a `String` does, and owns them. In fact, a `String` is a `Vec` of bytes with a
promise that they're text.

A position that doesn't exist stops the program, as with arrays. If you aren't sure, ask with
`get`. It gives you the `Option` from the last chapter:

```rust
fn main() {
    let amounts = vec![350, 405];
    match amounts.get(7) {
        Some(cents) => println!("{cents}"),
        None => println!("no such day"),
    }
    println!("{:?} {:?}", amounts.first(), amounts.last()); // Some(350) Some(405)
}
```

A function that only reads should ask for a slice, `&[i32]`, not for a `&Vec<i32>`. Then it takes
arrays and parts of a list too, just as `&str` does for texts.

## The usual mistake in C

```c,wrong
int main(void) {
    int room = 2, len = 0;
    int *amounts = malloc(room * sizeof(int));
    int input[] = {350, 405, 120};
    for (int i = 0; i < 3; i++) {
        if (len > room) { // should be >=
            room *= 2;
            amounts = realloc(amounts, room * sizeof(int));
        }
        amounts[len++] = input[i]; // the third one goes outside
    }
    printf("%d\n", amounts[2]);
    free(amounts);
}
# #include <stdio.h>
# #include <stdlib.h>
```

Every C program has a growing list like this somewhere, written by hand. Here `>` instead of `>=`
writes one number too far. It even prints 120 and seems to work. `push` has this logic once, tested
by everybody.
