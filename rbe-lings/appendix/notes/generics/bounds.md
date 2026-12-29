`T` can be any type at all, so you can do almost nothing with it. Not even print it. With a *bound*
you say what it must be able to do: `T: Display` means "any type that can be shown as text".

<!-- page -->

### When to use it

Ask only for what the function really uses. `fn show<T: Display>(x: T)` is useful for more types
than `T: Display + Clone + Debug`.

### In C and Python, and why Rust differs

In Python you just call `x.area()`, and if `x` doesn't have it, you get an error while running. In
C, with a `void *`, you don't even get that.

A bound is a contract with two sides. The *caller* sees what's needed before running anything:
"`Triangle` doesn't implement `HasArea`". And the *author* can't accidentally use something that
isn't in the contract. That's why error messages about generics can point at your line, and not at
the inside of somebody else's library.
