Three things that Python calls "a list" are separate in Rust: an **array** `[i32; 5]` has a fixed
length known while compiling, a **`Vec`** can grow (chapter 16), and a **slice** `&[i32]` is a view
of some elements of either.

<!-- page -->

### When to use which

- **Array** if the number is part of the idea: 7 weekdays, 3 colour channels, a 256-entry table.
- **`Vec`** for everything whose length you only know when the program runs. That's most lists.
- **Slice `&[T]`** as a function *parameter*. Then the function accepts arrays, `Vec`s and parts of
  them.

### In C

```c
#include <stddef.h>
long sum(const int *xs, size_t n) {
    long total = 0;
    for (size_t i = 0; i < n; i++) total += xs[i];
    return total;
}
```

A C array turns into a bare pointer when you pass it on, and its length is lost. So the length
travels separately, and nothing checks that `n` is right. Reading `xs[n]` compiles and returns
whatever is there.

### Why Rust does it this way

A slice is that same pointer *and* the length in one value, so they can't disagree. Every `xs[i]` is
checked, and a bad index stops the program with a message instead of reading strange memory.
Out-of-bounds access is one of the most common causes of security holes in C programs.

The check is cheap, and `for x in xs` avoids it altogether: no index, nothing to check.
