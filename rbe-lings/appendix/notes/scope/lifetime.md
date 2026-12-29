A *lifetime* is the stretch of the program during which a reference is valid. The compiler has kept
track of them all along. In this section you learn to name them, for the cases where it can't work
them out alone.

<!-- page -->

### What it's for

One thing only: making sure that a reference doesn't outlive the thing it points to.

```c
const char *greeting(void) {
    char text[20] = "hello";
    return text;                 // text is gone when the function ends
}
```

C compilers warn about this simple case, but if it goes through a struct or another function, they
no longer see it.

### Why does Rust need names for it?

The compiler looks at one function at a time, and at the others only by their signature. If a
function takes two references and returns one, the signature doesn't say *which* of the two the
result comes from. You write that down with `'a`.

An annotation **changes nothing**. It doesn't make anything live longer. It describes what's already
so, like a type. If it doesn't fit, you don't need another annotation but another owner.

### When you need it

Less often than this section suggests. In most functions the compiler fills it in (see *Elision*).
And if you're fighting with `'a` in a struct, a `String` instead of a `&str` is usually the better
answer.
