# Storing a tensor

Here is the struct you fill in for milestone 1 (it's given in `tensor/src/tensor.rs`):

```rust,ignore
pub const MAX_DIMS: usize = 6;

pub struct Tensor<T> {
    data: Arc<[T]>,
    offset: usize,
    ndim: usize,
    shape: [usize; MAX_DIMS],
    strides: [usize; MAX_DIMS],
}
```

Every field is a design decision. This page explains them, then the two pieces of Rust you need
for the milestone: walking every index of an n-dimensional shape, and the `Index` trait.

## `Arc<[T]>`: a shared, fixed-size buffer

`Arc<[T]>` is a reference-counted pointer to a slice. It is like `Arc<Vec<T>>` minus one level
of indirection: the counts and the elements live in a single heap block, and the `Arc` itself is
a fat pointer (address + length). You make one from a `Vec`:

```rust
use std::sync::Arc;

fn main() {
    let v = vec![1.0f32, 2.0, 3.0];
    let a: Arc<[f32]> = Arc::from(v);    // one allocation, elements copied over
    let b = Arc::clone(&a);              // no allocation: the count goes 1 -> 2
    println!("{} {}", a[1], Arc::ptr_eq(&a, &b)); // 2 true
    println!("strong count {}", Arc::strong_count(&a));
}
```

Why shared? Milestone 2's views (transpose, slices, ...) point into the *same* buffer as the
tensor they came from. Why `Arc` and not `Rc`? Milestone 5 hands tensors to `rayon`'s worker
threads, and `Rc` is not `Send`. Why `[T]` and not `Vec<T>`? A tensor never grows, so it doesn't
need `Vec`'s capacity, and the elements are immutable once shared: `Arc` only gives out `&[T]`.

## Fixed-size arrays for shape and strides

A `Vec<usize>` for the shape would be simpler, but then every view would allocate a new `Vec`,
and milestone 2's test counts allocations. Tensors in practice have few axes, so a
`[usize; MAX_DIMS]` inline in the struct plus `ndim` (how many entries are in use) costs a few
dozen bytes and no heap at all. The accessors hand out only the part in use:

```rust,ignore
pub fn shape(&self) -> &[usize] {
    &self.shape[..self.ndim]
}
```

This "small inline array" trick is common: `smallvec` and `arrayvec` package it as crates.

The derive of `Clone` would require `T: Clone`, even though cloning a tensor only clones the
`Arc`; that's why `Clone` is written by hand in the starting code. Derives add bounds on *every*
type parameter, whether or not the fields need them.

## Walking every index: an odometer

`to_vec` must return the elements in row-major order *whatever the strides are*, so it can't just
copy the buffer. It visits every multi-index `[0, 0, 0]`, `[0, 0, 1]`, ... like a car's
odometer: increment the last digit, and when it reaches its axis size, reset it and carry into
the previous one.

```rust
fn next_index(index: &mut [usize], shape: &[usize]) -> bool {
    for axis in (0..shape.len()).rev() {
        index[axis] += 1;
        if index[axis] < shape[axis] {
            return true;
        }
        index[axis] = 0; // carry
    }
    false // wrapped around: done
}

fn main() {
    let shape = [2, 3];
    let mut idx = [0, 0];
    loop {
        print!("{idx:?} ");
        if !next_index(&mut idx, &shape) {
            break;
        }
    }
    println!();
}
```

Note the shape of the loop: visit first, then advance. That handles a 0-d tensor (one element,
empty index) for free. An empty tensor needs a check up front, since it has no first element.

Keep the index in a `[usize; MAX_DIMS]` on the stack too, so `to_vec` allocates only its
result. And when the tensor is contiguous, skip all this: `as_slice()` gives the elements as one
slice, and `to_vec` on a slice is a single `memcpy`.

## Indexing with `[]`

`t[[1, 2]]` calls [`Index::index`](https://doc.rust-lang.org/std/ops/trait.Index.html). The
trait is generic over the index type, so one type can be indexed by several:

```rust,ignore
impl<T> Index<&[usize]> for Tensor<T> { type Output = T; /* you write this */ }

impl<T, const N: usize> Index<[usize; N]> for Tensor<T> {   // given: forwards
    type Output = T;
    fn index(&self, index: [usize; N]) -> &T { &self[&index[..]] }
}
```

The array version exists because trait selection doesn't coerce: in `t[&[1, 2]]` the index has
type `&[usize; 2]`, which is not `&[usize]`, so it would not find the slice impl. With the const
generic impl, `t[[1, 2]]` works for any number of axes, and a slice from elsewhere works with
`t[&idx[..]]`.

`index` returns a reference and has no way to report failure, so it panics; that's the
convention (`Vec` does the same). Provide `get` returning `Option<&T>` for callers who want to
check, and implement `Index` on top of it.

## Traps

- `from_vec` must check `data.len()` against the product of the shape. A wrong length would make
  later indexing read the wrong elements or panic far away from the real mistake.
- In `offset_of`, check every index against its axis size, not just the final position against
  the buffer length: `[0, 5]` in a 2 × 3 tensor lands inside the buffer, on the wrong element.
- An empty tensor's offset may point at (or past) the end of the buffer once views exist. Don't
  slice the buffer for it.

## See also

- [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html), and [`From<Vec<T>> for Arc<[T]>`](https://doc.rust-lang.org/std/sync/struct.Arc.html#impl-From%3CVec%3CT,+A%3E%3E-for-Arc%3C%5BT%5D,+A%3E)
- [`std::ops::Index`](https://doc.rust-lang.org/std/ops/trait.Index.html)
- The Reference: [const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)
- [Derive and trait bounds](https://doc.rust-lang.org/std/clone/trait.Clone.html#derivable): why `#[derive(Clone)]` adds `T: Clone`
