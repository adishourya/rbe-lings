Some traits have a type that belongs to them: an iterator has the type of the things it delivers. An
*associated type* is a slot for that, filled in once by whoever implements the trait.

<!-- page -->

### When to use which

- **Associated type** if there's only *one* sensible answer for each type. A `Vec<i32>`'s iterator
  delivers `i32`s, and that's that.
- **Generic parameter** if there can be several. `From<T>` is one: a `String` can be made from a
  `&str` and also from a `char`.

### Why Rust does it this way

With a parameter, you'd have to repeat it everywhere: `fn sum<I: Iterator<Item>, Item>(..)`. As the
previous page shows, that spreads through all your code. With an associated type you write `I:
Iterator`, and `I::Item` if you need it. And because there's only one answer, the compiler can
always work it out.

C has nothing to compare it with. It's the part of `void *` where you had to know what's behind the
pointer.
