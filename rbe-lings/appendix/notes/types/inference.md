You don't have to write most types. The compiler works them out, sometimes from code *further down*.

<!-- page -->

### When to write the type

- **Always** in function signatures, structs and constants. Rust requires it.
- For `parse()` and `collect()`, which can produce many types: `let n: i32 = s.parse().unwrap();`.
- Otherwise leave it out, unless it helps the reader.

### In C, and why Rust differs

Traditionally you write every type in C. In Python you write none, and mistakes surface when the
program runs. Rust checks as strictly as C, with stricter rules, but you type about as little as in
Python.

Why must functions be written out, when the compiler could work those out as well? The signature is
a promise to the callers. If it were inferred, changing a line inside a function could silently
change its type and cause errors in another file. This way, an error stays where the mistake is.
