This is the chapter where Rust becomes Rust. The question behind it: **who cleans up the memory, and
when?**

- Python: a caretaker in the background (reference counts and a garbage collector).
- C: you, with `free`.
- Rust: every value has one **owner**. When the owner goes, the value goes.

<!-- page -->

### What the rules prevent

With `free`, C programmers make the same four mistakes over and over:

| Mistake in C | What happens | In Rust |
| --- | --- | --- |
| forgot to `free` | memory fills up | the owner cleans up by itself |
| `free` twice | corrupted memory | there's only one owner |
| use after `free` | garbage, or a security hole | the borrow checker refuses it |
| pointer to a dead local variable | the same | lifetimes: refused |

Microsoft and Google's Chrome team have both reported that about 70% of their serious security
problems were memory errors of this sort.

### Why not just a garbage collector?

It would be easier for you. But it costs memory, and it can pause the program at moments you don't
choose. That's a problem in a browser, an operating system, a game or a tiny chip. Rust was meant
for exactly those, so its authors looked for a way to get the safety without the caretaker. (Early
Rust did have garbage-collected pointers. They were removed before version 1.0, when ownership
turned out to be enough.)

The idea of regions and lifetimes came partly from Cyclone, a research project for a safer C.

### How to read this chapter

It's normal to struggle with this. Nearly everyone fights the borrow checker for the first few
weeks. When it refuses something, ask: "who owns this, and could it be gone or changed while I'm
still using it?"
