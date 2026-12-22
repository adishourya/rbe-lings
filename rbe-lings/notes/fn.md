Functions look much like C's, with the types after the names. Two differences: the order in the file
doesn't matter, and the last line without a semicolon is the return value.

<!-- page -->

### What should a parameter look like?

This is the choice you'll make most often:

| The function wants to | Write |
| --- | --- |
| look at it | `&T` (`&str` for text, `&[T]` for lists) |
| change it | `&mut T` |
| keep it, or use it up | `T` |

Start with `&`. Small values such as numbers you simply pass as they are.

### In C, and why Rust differs

- **Header files.** C reads from top to bottom, so you announce functions in advance and keep the
  two versions in step. The Rust compiler looks at the whole crate at once.
- **What happens to my pointer?** From `void add(struct User *u)` in C you can't tell whether the
  function changes `u`, keeps it or frees it. That's in the documentation, if you're lucky. The
  three forms in the table put the answer in the signature, and the compiler holds everyone to it.
- **No default arguments and no overloading.** Rust leaves these out on purpose: a name always means
  one function. That's why you see pairs like `new` and `with_capacity`.
