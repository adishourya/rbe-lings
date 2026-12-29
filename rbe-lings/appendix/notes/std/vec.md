`Vec<T>` is Python's `list`: it can grow and shrink. The difference is that all elements have the
same type and lie next to each other in memory.

<!-- page -->

### When to use it

By default, for any list. As a function parameter, take `&[T]`, so arrays are welcome too. If you
know how many are coming, `Vec::with_capacity(n)` saves some moving around. For adding and removing
at the front there's `VecDeque`.

### In C

You build it yourself, again in every project: a pointer, a length, a capacity, and `realloc` when
it's full.

```c
#include <stdlib.h>
struct List { int *data; size_t len, cap; };

int push(struct List *l, int x) {
    if (l->len == l->cap) {
        size_t cap = l->cap ? l->cap * 2 : 4;
        int *p = realloc(l->data, cap * sizeof *p);
        if (!p) return -1;
        l->data = p;
        l->cap = cap;
    }
    l->data[l->len++] = x;
    return 0;
}
```

### Why Rust does it this way

`Vec` is exactly this: a pointer, a length and a capacity. Only it's been written once, properly,
for every type. And there's one catch that C leaves to you: after `realloc`, old pointers into the
list are no longer valid. The borrow checker watches for that.

What about a list with different types, as in Python? Make an enum with the possibilities, and a
`Vec` of that. You'll write `Vec` yourself in chapter 18.
