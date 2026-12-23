# You know Rust now

Really. What you've used in this chapter is what most Rust programs are made of. The rest is
practice, and looking things up.

**What's next in this course:**

- **Going deeper** (chapters 17 to 20): the same tools at the level of people who write libraries.
  How `Rc` and `Mutex` are built, your own `Vec` on raw memory, advanced traits, a small async
  runner, and macros that work like `derive`. Take what interests you.
- **The capstones** after that: larger projects in steps. A memory allocator, tensors, automatic
  derivatives, and parallel programs for any processor and any graphics card.
- **The appendix**, at the very end: the pages of Rust by Example, by topic. They're for when you
  need something once, such as formatting numbers in hexadecimal. Nothing there is locked, and
  nothing has to be done.

**Or build something of your own.** It's the best way to learn from here on. Ideas that fit in a
weekend:

- the expense program for real, with files and arguments
- a tool that finds duplicate files in a folder
- a small website with the crate `axum`
- a program you've already written in Python. You know what it should do, so you can concentrate on
  Rust.

When you're stuck: read the *whole* error from the top, then `rustc --explain E0382` with the
number of the error. The standard library is at https://doc.rust-lang.org/std, and has an example
for nearly everything.
