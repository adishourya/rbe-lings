The function that finds the largest of a list is the same for numbers and for names. With *generics*
you write it once: `T` stands for "some type".

<!-- page -->

### When to use it

- When the code would be exactly the same for several types. Containers are the best example:
  `Vec<T>`.
- **Not in advance.** Write it for the one type you have. When you need the second, make it generic.
  Every `T` makes the code harder to read.

### In C

There are two ways, and both lose something:

```c
#include <stddef.h>
#define MAX(a, b) ((a) > (b) ? (a) : (b))      // MAX(i++, j) can add 1 twice

void qsort(void *base, size_t n, size_t size,  // "some bytes": you say how many,
           int (*cmp)(const void *, const void *)); // and cast them back yourself
```

### Why Rust does it this way

The compiler makes a separate version for every type you use: one `largest` for `i32`, one for
`String`. This is called *monomorphisation*. Each version is as fast as if you'd written it by hand,
and the types are checked.

C++ templates work like that too. The difference is *when* the check happens. C++ traditionally
checks when somebody uses the template, and an error then points deep into a library's code. Rust
checks the generic function by itself, so you have to say up front what `T` must be able to do.
Those are *bounds*, a few pages on.

The price: longer compile times and bigger programs. If that matters, there's `dyn` (chapter 14).
