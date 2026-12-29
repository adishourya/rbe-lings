`impl Trait` means "some type that can do this, and I won't say which". Handy when the real name is
very long, or has no name at all, as with closures.

<!-- page -->

### When to use it

- **As a parameter**, `fn show(x: impl Display)`: the short way to write a simple generic.
- **As a result**, `-> impl Iterator<Item = u32>`: for iterators and closures. You could not write
  out their real type.

As a result it must always be *one* type. If you return a cat in one branch and a dog in the other,
you need `Box<dyn Animal>`.

### Why Rust has it

Without it you'd have to write `Map<Filter<Iter<'_, u32>, ...>>`, and for a closure you can't write
anything at all. The other way out was a `Box`, with an allocation that isn't needed. It also leaves
you free to change the inside later without breaking anyone's code: you've only promised what it can
do.
