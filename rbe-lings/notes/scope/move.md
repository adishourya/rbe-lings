In Python `b = a` gives a second name to the same thing. In Rust the value **moves** to `b`, and `a`
is finished. Like handing somebody a book: now they have it, and you don't.

<!-- page -->

### What to do when the compiler complains

"borrow of moved value" means you gave something away and still want to use it. In this order:

1. **Lend it**: pass `&a`. Right in most cases.
2. **Give it away later**: put the line that uses `a` first.
3. **Copy it**: `a.clone()`, if both really need their own.

### In C

```c
#include <stdlib.h>
struct Text { char *data; };

void example(void) {
    struct Text a = { malloc(10) };
    struct Text b = a;            // copies the pointer, not the text
    free(a.data);
    free(b.data);                 // the same memory again: undefined behaviour
}
```

### Why Rust does it this way

A move in Rust does the same as that C line: copy the pointer, quickly. The one difference is that
`a` can't be used any more. So there's always exactly one who cleans up.

Why not copy everything automatically, as C++ often does? Because copying a big list takes time, and
you'd not see it in the code. In Rust every expensive copy has `clone()` in it.

Numbers and `bool`s don't move, they're copied. There's nothing to clean up, so two copies do no
harm. Such types are `Copy`.
