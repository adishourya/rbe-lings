A *trait* is a list of things a type can do. "Anything that can be summarised." It says *what*, and
each type fills in *how*.

<!-- page -->

### When to use it

- If several types can do the same thing in their own way, and you want functions that accept all of
  them.
- To use what already exists: implement `Display`, and `println!` works with your type.

With only one type you don't need a trait. An ordinary method will do.

### Trait or enum?

Both can say "one of several kinds". The difference is what grows:

| | Enum | Trait |
| --- | --- | --- |
| the kinds | fixed, you know them all | anyone can add one |
| the operations | easy to add another | fixed: each type must have them all |
| example | card, cash, invoice | everything that can be printed |

When in doubt: start with an enum.

### In C

You make a struct full of function pointers. The Linux kernel does so everywhere:

```c
struct file_operations {
    long (*read)(void *file, char *buf, unsigned long n);
    int  (*close)(void *file);
};
```

It works, but you fill it by hand, and a pointer you forget is a crash.

### Why Rust does it this way

Python and C++ have classes that inherit from each other. Rust left that out on purpose. Inheritance
ties two things together: "can do the same" and "is built the same". Deep family trees are hard to
change afterwards.

Traits only do the first. They resemble the *type classes* of Haskell. You can also add them to a
type later, even to `i32`. One rule applies: the trait or the type must be your own. Otherwise two
libraries could define the same thing differently, and nobody would know which counts.
