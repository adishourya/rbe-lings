`Drop` lets you say what has to happen when a value goes: close a file, return a connection. It's
the "cleaning up by itself" of chapter 12, seen from the inside.

<!-- page -->

### When to use it

Seldom. If your struct contains a `String` or a `File`, those already clean up after themselves. You
need it only if you manage something Rust doesn't know about: memory from a C library, a temporary
folder, a lamp that has to go off.

### In C and Python, and why Rust differs

C has nothing; you call `close_connection(c)` and hope you reach that line. Python has `__del__`,
but when it runs is uncertain, so everybody uses `with`.

In Rust the moment is fixed: at the end of the scope, in reverse order of creation. Reverse, because
later things may depend on earlier ones. You can't call `x.drop()` yourself, since it would then
happen a second time at the end. `drop(x)` does work: it's a function that takes ownership and does
nothing.
