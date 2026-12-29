Things go wrong: a file isn't there, someone types letters instead of a number. Rust splits this in
two:

- **It may happen** (file not found): return a `Result`. The caller decides.
- **It should never happen** (a bug in the program): `panic!`, and stop.

<!-- page -->

### Which one?

| Situation | Use |
| --- | --- |
| something may be missing, and that's normal | `Option` |
| something can fail, and the caller wants to know why | `Result` |
| a mistake in the program itself | `panic!`, `assert!` |
| tests, examples, quick attempts | `unwrap()`, `expect("why")` |

### In C

```c
#include <stdio.h>
void save(const char *path) {
    FILE *f = fopen(path, "w");      // NULL if it fails
    fprintf(f, "hello\n");           // crashes then
    fclose(f);                       // can fail too; hardly anyone looks
}
```

Every function has its own signal: `NULL`, `-1`, 0, or `errno`. Ignoring it is the easiest thing to
do.

### Why not exceptions, as in Python?

They're easy to write, but invisible. From `load_user(id)` you can't see that it might raise five
different errors. And every line may suddenly leave the function, which makes it hard to keep things
tidy.

In Rust an error is an ordinary value, and its type is in the signature. Ignoring a `Result` gives a
warning. That would be a lot of typing, so `?` was invented: one character for "if it fails, pass it
on". You still see where things can go wrong, but it's not in the way.
