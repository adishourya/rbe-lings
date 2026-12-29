`Box<T>` puts a value on the heap and gives you the pointer. It's `malloc` that calls `free` by
itself.

<!-- page -->

### When to use it

Less often than you'd think, because `Vec` and `String` already use the heap themselves. Three
reasons:

- a type that contains itself (lists, trees);
- `Box<dyn Trait>`, when you don't know the exact type;
- a very large value that you don't want to keep copying around.

### In C and Python, and why Rust differs

In Python *everything* is on the heap, even a number. That's easy, and one of the reasons why it's
slow. In C you choose, and Rust kept that: values are on the stack unless you ask. The stack is
fast, since setting space aside is just moving a pointer.

The difference from `malloc`: a `Box` is never NULL, never uninitialised, has exactly one owner and
is freed exactly once. While running it's still only a pointer.
