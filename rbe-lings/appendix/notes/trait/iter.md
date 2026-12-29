An iterator is something you can keep asking: "do you have another?" The answer is `Some(value)`, or
`None` if it's done. That's the whole trait: one method, `next`.

<!-- page -->

### When to use it

- `for` for ordinary loops with something happening in them.
- A chain such as `.filter(..).map(..).sum()` when you make one result out of a list.
- Your own `Iterator` if you deliver values one at a time: lines from a file, pages from a website.

### In C and Python, and why Rust differs

It's Python's generator, but the end is a normal value and not a `StopIteration` exception. In C
you'd write a struct with the position in it, and a `next_item()` that returns 0 when finished. The
compiler turns the Rust version into something similar.

Iterators are *lazy*: `.map(..)` alone does nothing until somebody asks for the results. So no
intermediate lists are made. In a release build the chain usually becomes one loop, as fast as the
one you'd write by hand. The Rust world calls this a *zero-cost abstraction*, an expression from
C++: you don't pay for writing it more readably.
