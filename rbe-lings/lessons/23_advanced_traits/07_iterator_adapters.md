# Writing your own iterator adapter

Chapter 13 showed how to implement `Iterator` for a type of your own. `map`, `filter`, `zip` and
friends are a different kind of iterator: **adapters**, which wrap *another* iterator and
transform what it yields. std has a few dozen; the `itertools` crate adds a hundred more. This
lesson shows how they are built, so you can write the one you need.

An adapter has three parts:

1. **A struct** that owns the inner iterator, plus whatever state the adapter needs.
2. **An `Iterator` impl** for the struct, whose `next` pulls from the inner iterator.
3. **An extension trait** with a blanket impl for every `Iterator`, so callers can write
   `.my_adapter()` in a chain. (Previous lesson: that's exactly how `itertools` works.)

## Example: `pairwise`

Yield consecutive pairs: `[1, 2, 3, 4]` → `(1, 2), (2, 3), (3, 4)`.

```rust
// 1. The struct: generic over the inner iterator `I`, not over closures or items.
struct Pairwise<I: Iterator> {
    inner: I,
    prev: Option<I::Item>,
}

// 2. The Iterator impl.
impl<I> Iterator for Pairwise<I>
where
    I: Iterator,
    I::Item: Clone,
{
    type Item = (I::Item, I::Item);

    fn next(&mut self) -> Option<Self::Item> {
        // First call: prime `prev` with the first element.
        if self.prev.is_none() {
            self.prev = Some(self.inner.next()?);
        }
        let next = self.inner.next()?;
        let prev = self.prev.replace(next.clone())?;
        Some((prev, next))
    }
}

// 3. The extension trait and its blanket impl.
trait PairwiseExt: Iterator + Sized {
    fn pairwise(self) -> Pairwise<Self> {
        Pairwise { inner: self, prev: None }
    }
}

impl<I: Iterator> PairwiseExt for I {}

fn main() {
    let diffs: Vec<i32> = [1, 4, 9, 16]
        .into_iter()
        .pairwise()
        .map(|(a, b)| b - a)
        .collect();
    println!("{diffs:?}"); // [3, 5, 7]
}
```

Details worth copying:

- `pairwise` has a **default body** in the trait, so the blanket impl is empty. One impl,
  every iterator.
- The trait has `Sized` as a supertrait, because `pairwise` takes `self` by value. (Or put
  `where Self: Sized` on the method, as std does, to keep the trait dyn compatible.)
- Bounds that only `next` needs (`I::Item: Clone`) go on the `Iterator` impl, not on the struct.
  Keep struct definitions as unconstrained as possible.

## Adapters that take closures

An adapter with a closure stores it as a generic field, just like `std::iter::Map<I, F>`:

```rust,ignore
struct Inspect2<I, F> { inner: I, f: F }

impl<I: Iterator, F: FnMut(&I::Item)> Iterator for Inspect2<I, F> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        let item = self.inner.next()?;
        (self.f)(&item);   // parentheses: call the field, not a method named `f`
        Some(item)
    }
}
```

`FnMut` (not `Fn`) is the right default: `next` has `&mut self`, so the closure may mutate
its captures, and callers can pass more closures that way.

## Doing it well

- **`size_hint`.** `collect` uses it to pre-allocate. If your adapter yields a predictable
  number of items, override `size_hint` from the inner one's (for `pairwise`: one less).
  Getting it *wrong* is allowed by the contract but wastes allocations; never over-promise a
  lower bound.
- **`FusedIterator`.** Once an iterator returns `None`, it may return `Some` again unless it is
  *fused*. If your adapter can promise "`None` forever after the first `None`", implement the
  marker trait `std::iter::FusedIterator` (when the inner iterator is fused too).
- **`DoubleEndedIterator`, `ExactSizeIterator`.** Implement them when they make sense, so
  `.rev()` and `.len()` keep working after your adapter.
- **Laziness.** An adapter must do no work until `next` is called. Don't pull from the inner
  iterator in the constructor.

## Traps

- **Name clashes.** If std later adds a method with the same name to `Iterator` (it has
  happened: `intersperse`, `flatten`), calls become ambiguous or silently switch to std's.
  `itertools` has hit this several times.
- **Borrowing the inner iterator.** An adapter over `&mut I` works because `&mut I` is itself
  an `Iterator` when `I` is: `it.by_ref().take(3)` uses exactly that.
- **Returning `impl Iterator` is often enough.** If you just need a named combination of
  existing adapters, `fn evens(it: impl Iterator<Item = u32>) -> impl Iterator<Item = u32>`
  avoids writing a struct at all. Write a struct when you need state no closure chain can hold.

### See also

- [`std::iter`](https://doc.rust-lang.org/std/iter/index.html), especially "Implementing Iterator"
- [`std::iter::Map`'s source](https://doc.rust-lang.org/src/core/iter/adapters/map.rs.html) for a real adapter
- [`FusedIterator`](https://doc.rust-lang.org/std/iter/trait.FusedIterator.html)
- The [`itertools`](https://docs.rs/itertools) crate, a catalogue of adapters built this way
