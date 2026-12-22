With `match` you must cover every case. Sometimes only one interests you. `if let` is the short form
for that: "if the value looks like this, take out the contents and do something".

<!-- page -->

### When to use it

For one interesting case, where the others need nothing or one common `else`. Once you get to an
`else if let`, use `match`. You also give something up: `if let` doesn't warn you when the enum gets
a new case.

### In C, and why Rust has it

```c
#include <stdio.h>
void greet(const char *name) {
    if (name != NULL)
        printf("hello %s\n", name);
}
```

`if let Some(name) = name { ... }` looks much the same. The difference is that in C the check and
the use aren't connected: leave out the `if`, and it still compiles. In Rust the *inner* `name`
exists only within the braces. The check is what gives you the value.
