Python has one `int` and hides how it's stored. Rust, like C, makes you choose: how many bits, and
can it be negative? That's because the program works directly with the processor's own number types.

<!-- page -->

### Which one to use

- `i32` for ordinary whole numbers. It's the default.
- `usize` for lengths and positions in a list. Indexing requires it.
- `u8` for raw bytes; `i64` or `u64` when numbers get big (file sizes, milliseconds since 1970).
- `f64` for decimals. Use `f32` when you have millions of them, as in graphics.
- Never floats for money: count whole cents in an `i64`.

### In C

| C | Rust |
| --- | --- |
| `int` (at least 16 bits, usually 32) | `i32` (always 32) |
| `long` (64 bits on Linux, 32 on Windows) | `i64` |
| `size_t` | `usize` |
| `char` (one byte) | `u8` |
| no equivalent | `char` (one Unicode character, 4 bytes) |

### Why Rust does it this way

- **The size is in the name.** Code that assumes `long` has 64 bits breaks on Windows. `i64` means
  the same everywhere.
- **Overflow isn't a trap.** In C, overflowing a signed `int` is *undefined behaviour*: the compiler
  may do anything. In Rust it panics in debug builds and wraps around in release builds. If you want
  something particular, say so: `checked_add`, `wrapping_add`, `saturating_add`.
- **No uninitialised values.** Reading a C variable before setting it gives you garbage. In Rust it
  doesn't compile.
