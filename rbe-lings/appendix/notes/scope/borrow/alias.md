The central rule: at any moment, a value has **either many readers or one writer**. Never both.

<!-- page -->

### Why this rule?

It looks strict if you only have one thread. But this breaks in C++, and in C with `realloc`:

```c
#include <stdlib.h>
void example(void) {
    int *list = malloc(4 * sizeof *list);
    int *first = &list[0];
    list = realloc(list, 1000 * sizeof *list);   // may move to another place
    *first = 5;                                  // writes to the old place
    free(list);
}
```

Making the list longer can move it, and `first` still points to the old address. In Rust that's `let
first = &v[0]; v.push(5);`, and it doesn't compile: `first` is a reader, `push` wants to write.

You know the same problem from Python: "dictionary changed size during iteration". There you find
out while running.

### What you get in return

- **Threads.** Two threads that write at the same time are impossible, by the same rule. See chapter
  17.
- **Speed.** The compiler knows that nobody else changes the value behind an `&`, so it needn't keep
  reading it from memory. C has `restrict` for this, a promise nobody checks.

### If you get stuck

A borrow lasts until its *last use*, not until the `}`. Often it's enough to change the order of two
lines. Or copy out the one number you need (`let first = v[0];`).
