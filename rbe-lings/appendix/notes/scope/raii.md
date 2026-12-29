When a variable goes out of scope, Rust cleans up what it owns: memory, but also files and network
connections. The name RAII comes from C++ and is terrible. The idea is simple: *cleaning up happens
by itself*.

<!-- page -->

### When to use it

Always, without doing anything. Write `drop(x)` only if something should go *earlier*, for example a
lock you no longer need.

### In C and Python

```c
#include <stdio.h>
#include <stdlib.h>
int load(const char *path) {
    FILE *f = fopen(path, "r");
    if (!f) return -1;
    char *buf = malloc(1000);
    if (!buf) return -1;          // forgot fclose(f)
    free(buf);
    fclose(f);
    return 0;
}
```

Every exit has to undo everything that was done up to there. Python has `with open(...) as f:`,
which solves it, if you remember to use it.

### Why Rust does it this way

In Rust the cleaning up belongs to the *type*. Whoever wrote `File` said once how to close it, and
it then happens on every way out: at the end, on `return`, on `?` and on a panic. You can't forget
it, because there's nothing to do.

One thing isn't promised: memory leaks are still possible, for example with two `Rc`s pointing at
each other. A leak is a waste, but not dangerous, so Rust allows it.
