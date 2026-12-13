# Reductions

A *reduction* turns many elements into one: a sum, a mean, a maximum. Over the whole tensor it's
a fold. The interesting case is reducing **along one axis**: summing a `[2, 3]` matrix along
axis 0 adds the two rows (result `[3]`), along axis 1 adds within each row (result `[2]`).

```text
a = [[0, 1, 2],          a.sum_axis(0) = [3, 5, 7]
     [3, 4, 5]]          a.sum_axis(1) = [3, 12]
```

## Lanes

Fix every index except the one on `axis`, and move along `axis`: the elements you visit form a
*lane*. Reducing along `axis` means reducing each lane to a single value. The result has one
value per lane, so its shape is the input's shape with `axis` removed.

Milestone 4 asks for one general function, and the rest become one-liners on top of it:

```rust,ignore
pub fn reduce_axis(&self, axis: usize, keepdim: bool, f: impl Fn(&[T]) -> T) -> Tensor<T>

pub fn sum_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
    self.reduce_axis(axis, keepdim, |lane| lane.iter().fold(T::ZERO, |acc, &x| acc + x))
}
```

Passing each lane as a slice lets `f` do anything: count, take the first element, find the max.

How do you get lanes as slices when a lane of axis 0 is spread across the buffer? With what you
already have: `permute` the axis to the end (a free view), `to_vec` (one copy into row-major
order), and now every lane is one consecutive chunk, `chunks(len)`:

```rust
fn main() {
    // a [2, 3] matrix, reduced along axis 0: permute to [3, 2], copy, chunk by 2
    let permuted_copy = vec![0, 3, 1, 4, 2, 5];
    let sums: Vec<i32> = permuted_copy.chunks(2).map(|lane| lane.iter().sum()).collect();
    println!("{sums:?}"); // [3, 5, 7]
}
```

The `Fn(&[T]) -> T` closure is called once per lane. Taking `impl Fn` (static dispatch) means
each call site gets its own monomorphised copy of `reduce_axis`, and the closure is inlined.

## keepdim

With `keepdim = true` the reduced axis stays, with size 1: `[2, 3]` summed along axis 1 is
`[2, 1]` instead of `[2]`. That looks like a detail, but it's what makes the result broadcast
back against the input:

```rust,ignore
let row_sums = a.sum_axis(1, true);   // [2, 1]
let normalised = &a / &row_sums;      // [2, 3] / [2, 1]: each row divided by its own sum
let centered = &a - &a.mean_axis(0, true); // [2, 3] - [1, 3]
```

Without keepdim, `[2]` would align with the *last* axis of `[2, 3]` and fail (or, for a square
matrix, silently divide by the wrong thing). Autograd (part 3) relies on this too.

## Generic numbers

`T: Num` (given in `num.rs`) bundles what arithmetic needs: `Add`, `Mul`, ..., `Copy`, the
constants `ZERO` and `ONE`, and `from_usize` to divide a sum by a count for `mean`. Rust has no
built-in numeric trait; crates like `num-traits` provide one. Writing your own keeps the bounds
exactly as small as the library needs.

`max` uses `PartialOrd`, not `Ord`, because floats are only partially ordered: `NaN` is neither
less than, equal to, nor greater than anything. That's also why you can't call `iter().max()` on
floats. Fold with `if x > best { x } else { best }` instead, and **start from the first element**,
not from zero: the maximum of `[-3, -1]` is `-1`.

## Traps

- An axis of size 0 gives empty lanes, and `chunks(0)` panics. Handle it before chunking: there
  is still one lane per index of the other axes, and `f(&[])` decides what an empty lane means
  (0 for a sum, a panic for a max).
- `mean` and `max` of nothing are undefined: panic with a clear message.
- Reductions must work on views: a transposed or broadcast tensor goes through the same
  `permute` + `to_vec` path, so they come for free if `to_vec` is right.

## See also

- [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks) and [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold)
- [`PartialOrd`](https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html) and [`f64::total_cmp`](https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp) if you ever need a total order
- The Book: [closures and the `Fn` traits](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [NumPy: `keepdims`](https://numpy.org/doc/stable/reference/generated/numpy.sum.html)
