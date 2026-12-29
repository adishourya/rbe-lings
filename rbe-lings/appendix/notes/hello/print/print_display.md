`{:?}` shows a value the way a programmer wants to see it. `{}` shows it the way a *user* should.
Only you know what that looks like for your type, so you write it yourself. The page uses `impl ...
for` before explaining it. Read it as "here is how my type does this".

<!-- page -->

### When to use it

Implement `Display` for types that have one obvious text form: a price, a date, a temperature, an
error message. Skip it for types that don't, like a settings struct, and use `Debug` there. You also
get `.to_string()` for free.

### In C

You'd write `int price_to_string(char *buf, size_t size, struct Price p)`, and every caller has to
bring a buffer that's big enough. `printf` can't be taught about your struct.

### Why Rust does it this way

`write!(f, ...)` writes into whatever `f` is: the screen, a file, a `String`. So you write the
formatting once, it works everywhere, and nobody guesses a buffer size. The method returns a
`Result` because writing can fail, for example when the disk is full. `printf` reports that too,
through a return value that hardly anyone checks.
