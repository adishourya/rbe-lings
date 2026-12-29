There are a few things the compiler can't check. In an `unsafe` block you may do them anyway, and
*you* are then responsible for their being right.

<!-- page -->

### When to use it

Nearly never in ordinary programs. It's for calling C, controlling hardware, and building things
like `Vec`. "The borrow checker won't let me" is **not** a reason: it's usually right.

### In C, and why Rust differs

All of C is, in effect, one big `unsafe` block. If it crashes, the cause can be anywhere.

Why does Rust have it at all? Because at the bottom somebody has to work with raw memory. `Vec`,
`Box` and `Mutex` are built with `unsafe` inside. The idea is a division: a small piece, checked
extra carefully, with a safe outside. If something goes wrong in memory, you only have to look
there.

A common misunderstanding: `unsafe` doesn't switch anything off. The borrow checker keeps working.
You only get a few extra powers, such as following a raw pointer. Chapter 18 goes into this.
