Turning values into text, and text into values: `to_string()` and `parse()`. The first always works.
The second can fail, because people type anything.

<!-- page -->

### When to use it

- Implement `Display`, not `ToString`: `to_string()` comes with it.
- Implement `FromStr`, and `"...".parse::<YourType>()` works.

### In C

```c
#include <stdlib.h>
int main(void) {
    int a = atoi("0");       // 0
    int b = atoi("hello");   // also 0
    return a + b;
}
```

`atoi` can't tell you that something went wrong. `strtol` can, but the check takes several lines,
with an end pointer and `errno`.

### Why Rust does it this way

`"hello".parse::<i32>()` returns an `Err`, and you have to decide what happens next. Python raises a
`ValueError` here, which does the job too, but you can't see from `int(x)` that it might. In Rust,
the return type tells you.
