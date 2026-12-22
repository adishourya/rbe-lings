`?` after a call means: "if it went well, give me the value; if not, stop here and return the
error."

<!-- page -->

### When to use it

Whenever your function can't solve the problem itself. Handle the error at the place that knows what
to do, often only in `main`. It works only in functions that return a `Result` or an `Option`
themselves.

### In C and Python, and why Rust has it

In C you write this after *every* call:

```c
int step(void);
int all_steps(void) {
    int err;
    if ((err = step()) < 0) return err;
    if ((err = step()) < 0) return err;
    return 0;
}
```

In Python you write nothing, and you can't see where it might leave the function. `?` lies in
between: just one character, but visible.

At first there was a macro, `try!(...)`. With several calls in a row it became unreadable:
`try!(try!(open()).read())`. So in 2016 it became an operator: `open()?.read()?`. It also converts
the error with `From`, so that one function can pass on different kinds.
