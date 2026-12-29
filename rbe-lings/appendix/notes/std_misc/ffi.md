Rust can call functions from C, and the other way round. Decades of C libraries are therefore
available to you.

<!-- page -->

### When to use it

If a good C library exists: SQLite, OpenSSL, a camera's driver. Look on crates.io first, because
somebody has usually already wrapped it. If you do it yourself, put the `unsafe` in a few small
functions, and give the rest of your program a safe version.

### Why `unsafe`?

The compiler can't look into C code. Does the function keep your pointer? May it be NULL? Who frees
the memory? It's in the C documentation, not in the types. With `unsafe` you say: "I've read it, and
it's right."

### Why it works so well

Rust has no garbage collector or runtime that would have to come along, and `#[repr(C)]` gives
structs the same layout as in C. A call costs as much as one from C to C. The authors wanted this
from the start: nobody rewrites a browser or a kernel in one go. So Rust had to fit in, piece by
piece. Firefox and Linux now do it this way.
