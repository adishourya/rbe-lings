A macro is code that writes code, before the real compiling starts. You recognise it by the `!`.

<!-- page -->

### When to use it

As a last resort. Try a function first, then a generic function. A macro is right only if those
can't do it:

- a varying number of arguments (`vec![1, 2, 3]`);
- the same `impl` for ten types;
- a notation of your own.

Macros are harder to read, and give worse error messages.

### In C

```c
#define SQUARE(x) x * x
int a = SQUARE(1 + 2);      // 1 + 2 * 1 + 2 = 5, not 9
```

The preprocessor pastes text and knows nothing of C.

### Why Rust does it this way

A Rust macro works with *pieces of code*, not with text. `$x:expr` is a complete expression, so
`square!(1 + 2)` is 9. Macros are also *hygienic*: a variable `temp` inside the macro can't collide
with your own `temp`. Rust took that from Scheme.

The `!` is there on purpose. It warns you that something may happen that a function can't do, such
as an early `return`.
