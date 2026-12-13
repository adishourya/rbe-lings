# Views: new shapes without copying

A *view* is a tensor that shares its buffer with another one and only differs in `offset`,
`shape` and `strides`. Because those three live inline in the struct (last lesson), and cloning
an `Arc` only bumps a counter, making a view is a handful of integer writes: no allocation, no
copying, whatever the size of the data. Milestone 2's test proves it by counting every heap
allocation the code makes.

## Each view is a small change of layout

Take `a`, shape `[3, 4]`, strides `[4, 1]`, offset 0.

- **transpose(0, 1)**: swap the shape entries *and* the stride entries: shape `[4, 3]`, strides
  `[1, 4]`. `permute(&axes)` is the general version: axis `i` of the result is axis `axes[i]`
  of the input.
- **narrow(1, 1, 2)**, the columns `1..3`: shape `[3, 2]`, strides unchanged, and the offset
  moves to the first element kept: `offset + 1 * strides[1]`.
- **select(0, 2)**, row 2 with the axis dropped: offset `+ 2 * 4`, shape `[4]`, strides `[1]`.
- **unsqueeze(0)**: shape `[1, 3, 4]`. A size-1 axis is never stepped along, so any stride is
  correct; pick one that keeps a contiguous tensor's strides row-major.

```rust
fn main() {
    // the layout of `a` and of its column slice a[:, 1..3]
    let buffer: Vec<i32> = (0..12).collect();
    let (offset, strides) = (1, [4, 1]);
    let shape = [3, 2];
    for i in 0..shape[0] {
        let row: Vec<i32> = (0..shape[1])
            .map(|j| buffer[offset + i * strides[0] + j * strides[1]])
            .collect();
        println!("{row:?}"); // [1, 2] / [5, 6] / [9, 10]
    }
}
```

## Contiguous or not

A tensor is *contiguous* when its elements, read in row-major order, are consecutive in the
buffer, i.e. its strides are the row-major strides of its shape (ignoring size-1 axes). Whole
rows of a matrix are contiguous (just offset); a column slice or a transpose is not.

Some operations need contiguity. `reshape` is the classic one: reshaping reinterprets the
row-major order, and for a transposed matrix the row-major order doesn't match memory order, so
no strides can describe the result. Real libraries try hard to find strides anyway (and
PyTorch's `view` refuses when it can't); here the rule is simpler:

- `contiguous()` returns `self.clone()` (free) if already contiguous, otherwise copies into a
  fresh row-major buffer;
- `reshape` calls `contiguous()` first, then builds a view with the new shape and its row-major
  strides, *keeping the offset*.

That last bit is easy to forget: `a.narrow(0, 1, 1).reshape(&[4])` must start at row 1.

## Counting allocations

The milestone 2 test installs `rbe_alloc::CountingAlloc` as the global allocator, a wrapper
around `System` that counts every `alloc` call:

```rust,ignore
#[global_allocator]
static ALLOC: CountingAlloc<std::alloc::System> = CountingAlloc::new(std::alloc::System);

let before = ALLOC.allocations();
let v = a.transpose(0, 1);
assert_eq!(ALLOC.allocations() - before, 0);
```

`#[global_allocator]` replaces the allocator that `Box`, `Vec`, `Arc` and everything else use,
for the whole program. That makes it a precise measuring tool: if your `permute` collects the
new axes into a `Vec`, or your `transpose` builds the new shape with `to_vec()`, the test sees
it. Work on the fixed-size arrays directly: `shape.swap(a, b)`, `copy_within` to shift entries,
plain indexing.

## Traps

- **Validate before you build.** `permute(&[0, 0])` must panic, not produce a tensor that reads
  axis 0 twice. Checking "is this a permutation" without allocating: a `[bool; MAX_DIMS]` of
  "seen" flags.
- **Offsets add up.** A view of a view starts at the parent's offset plus its own shift.
- **Strides of a broadcast can be 0** (next milestone), and size-0 axes mean the offset may
  point past the buffer's end. Code that only goes through the layout formula is fine with both.
- `reshape` of a non-contiguous tensor *does* allocate, once, for the copy. That's expected.

## See also

- [`slice::swap`](https://doc.rust-lang.org/std/primitive.slice.html#method.swap) and [`slice::copy_within`](https://doc.rust-lang.org/std/primitive.slice.html#method.copy_within)
- [`#[global_allocator]`](https://doc.rust-lang.org/std/alloc/index.html#the-global_allocator-attribute) and [`GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
- [PyTorch: tensor views](https://pytorch.org/docs/stable/tensor_view.html): which operations are views there
- [NumPy: copies and views](https://numpy.org/doc/stable/user/basics.copies.html)
