A function can return "some animal" without saying which. As the sizes differ, you put it behind a
pointer: `Box<dyn Animal>`. `dyn` means that the right method is looked up while running.

<!-- page -->

### When to use which

- **Generics / `impl Trait`**: when the type is known while compiling. Fast, and the default.
- **`dyn Trait`**: when different types go into *one* list, or when the choice is only made while
  running, for example from a settings file.
- **An enum**: when you know all the kinds. Often the simplest.

### In C, and why Rust differs

`Box<dyn Animal>` is two pointers: one to the value, one to a table with its functions. It's the
struct of function pointers from the previous note, made by the compiler.

In Python *every* call is looked up like this, and in Java nearly every one. Rust lets you see it:
the word `dyn` says that there's a small cost, one extra jump per call, and that the compiler can't
build the function into the caller. In the early days you wrote just `Box<Animal>`. The word was
added because that looked too much like an ordinary type.
