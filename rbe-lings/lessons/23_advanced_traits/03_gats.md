# Generic associated types

An associated type is a type *chosen by the implementor*: `Iterator::Item`. A **generic
associated type** (GAT, stable since Rust 1.65) is an associated type that takes its own
generic parameters, most often a lifetime:

```rust,ignore
trait LendingIterator {
    type Item<'a> where Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}
```

Why would you want that? Because of a limit of `Iterator` you may already have hit.

## The problem: `Iterator` can't lend

`Iterator::next` takes `&mut self` and returns `Option<Self::Item>`. `Item` is one fixed
type, chosen once for the whole iterator, so it can't mention the lifetime of that particular
`&mut self` borrow. The items an iterator hands out must therefore be independent of the
iterator: you can `collect()` them all and keep them while the iterator moves on.

That rules out an iterator over *overlapping mutable windows* of a buffer: `[a, b, c]`,
then `[b, c, d]`, and so on. Each window aliases the previous one, so two of them must never
be alive at the same time. `slice::windows` exists, but only for shared `&[T]`; there is no
`windows_mut`, because with `Iterator` this would compile:

```rust,ignore
let mut it = buf.windows_mut(3);
let w1 = it.next().unwrap();   // &mut [a, b, c]
let w2 = it.next().unwrap();   // &mut [b, c, d]  - overlaps w1!
w1[1] = 0; w2[0] = 1;          // two &mut to `b`: undefined behaviour
```

## The fix: let the item borrow from `next`'s `&mut self`

With a GAT the item type gets a lifetime parameter, and `next` instantiates it with the
lifetime of *its own* borrow of `self`:

```rust
trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>>;
}

struct WindowsMut<'s, T> {
    buf: &'s mut [T],
    size: usize,
    start: usize,
}

impl<'s, T> LendingIterator for WindowsMut<'s, T> {
    type Item<'a> = &'a mut [T] where Self: 'a;

    fn next(&mut self) -> Option<&mut [T]> {
        let window = self.buf.get_mut(self.start..self.start + self.size)?;
        self.start += 1;
        Some(window)
    }
}

fn main() {
    let mut data = [1, 2, 3, 4, 5];
    let mut windows = WindowsMut { buf: &mut data, size: 2, start: 0 };
    // Each window is a reborrow of `windows`: it must be dead before the next `next()`.
    while let Some(w) = windows.next() {
        w[1] += w[0]; // running prefix sum, in place
    }
    println!("{data:?}"); // [1, 3, 6, 10, 15]
}
```

The returned `&mut [T]` borrows from `&mut self`, so `windows` stays mutably borrowed as long
as `w` is alive, and calling `next()` again while holding `w` is a borrow error. The aliasing
bug above becomes a compile error, exactly what we wanted.

Notice that `while let` works but `for` does not: `for` is sugar for `IntoIterator` and
`Iterator`, which can't express this. There's no `collect()` either, and that's the point.

## Why `where Self: 'a`?

`Item<'a> = &'a mut [T]` is only a valid type if `T` outlives `'a`. The `where Self: 'a`
bound on the declaration says "`Item<'a>` is only ever asked for when `Self` lives at least
as long as `'a`", which gives the impl the guarantee it needs. The compiler insists on it: leave
it out and you get "missing required bound on `Item`" with a suggestion to add exactly this.
It's the most common GAT papercut; when in doubt, add `where Self: 'a`.

## Other uses

- **Type families.** `trait PointerFamily { type Ptr<T>: Deref<Target = T>; }` lets a data
  structure be generic over `Rc` vs `Arc` (`RcFamily::Ptr<Node>`).
- **Borrowing views.** A `Container` trait with `type View<'a>` lets an implementor return a
  `&'a str` from one type and a `Cow<'a, str>` from another.
- **Async traits.** Before `async fn` in traits was stable, GATs were how a trait method could
  return a future that borrows `self`.

## Traps

- Generic code over a lending iterator needs higher-ranked bounds to say something about every
  item: `where for<'a> I::Item<'a>: Debug`. These get unwieldy fast; keep lending iterators
  for the cases that need them.
- GATs are not dyn compatible: you can't make a `dyn LendingIterator`.

### See also

- The Reference: [Associated types](https://doc.rust-lang.org/reference/items/associated-items.html#associated-types) (generic ones included)
- The GAT stabilisation post: <https://blog.rust-lang.org/2022/10/28/gats-stabilization.html>
- [`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows), and why there's no `windows_mut`
