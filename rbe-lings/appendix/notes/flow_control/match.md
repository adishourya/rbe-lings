`match` compares a value with a number of patterns and runs the first one that fits. It resembles
C's `switch`, but can do much more, and it checks that you haven't forgotten anything.

<!-- page -->

### When to use it

- `match` if there are several cases, and always for enums.
- `if let` if you care about only one case.
- plain `if` for yes-or-no questions such as `x > 10`.

### In C

```c
const char *name(int code) {
    const char *s = "?";
    switch (code) {
        case 200: s = "ok";          // no break...
        case 404: s = "not found";   // ...so 200 ends up here as well
    }
    return s;
}
```

### What Rust does differently, and why

- **No fall-through.** One arm runs, and that's it. In C you need `break`, and forgetting it is a
  classic bug. For "both cases do the same", write `200 | 201 =>`.
- **Every case must be covered**, by name or with `_`. This is the biggest gain: when an enum gets a
  new case, the compiler shows you all the places that need work. So use `_` sparingly with your own
  enums, because it turns that help off.
- **It works on anything**: text, tuples, ranges, enums with data. C's `switch` takes only integers.
- **It has a value**, like `if`.
