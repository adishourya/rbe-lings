Rust never converts one number type to another by itself. `as` is how you ask for it.

<!-- page -->

### When to use it

- `i64::from(x)` or `x.into()` when the value always fits, such as `i32` to `i64`. It compiles
  *only* if nothing can be lost.
- `u8::try_from(x)` when it might not fit. You get a `Result`.
- `x as u8` when you really want bits cut off, or to go between floats and integers.

A good habit: read every `as` as "I've thought about what happens to large and negative values".

### In C

```c
unsigned int size = 10;
int offset = -1;
int smaller = offset < size;     // 0! -1 is turned into 4294967295 first
```

C converts silently by a list of rules that even experienced programmers get wrong. This kind of
comparison has caused real security bugs.

### Why Rust does it this way

`offset < size` with different types doesn't compile in Rust. You have to say what you mean. That's
more typing, and it's meant to be: each conversion that could lose something is visible in the code.

`as` itself is also tamer than in C. Converting a float that's too big for an integer is undefined
behaviour there. In Rust you get the largest value that fits: `300.0 as u8` is 255.
