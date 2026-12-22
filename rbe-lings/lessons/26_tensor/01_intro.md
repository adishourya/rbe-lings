# Tensors: shape, strides and offset

In this part of the capstone you build `rbe-tensor`, a small n-dimensional array library in the
spirit of NumPy's `ndarray` or PyTorch's `Tensor`. Over six milestones it grows from "a `Vec`
with a shape" to views that never copy, broadcasting arithmetic, reductions, a parallel matrix
multiply and a derive macro. Part 3 builds automatic differentiation on top of it, and the GPU
chapters run its matmul on your graphics hardware.

1. `tensor/src/tensor.rs`: the memory layout (shape, strides, offset), indexing.
2. `tensor/src/view.rs`: zero-copy views over a shared `Arc<[T]>` buffer.
3. `tensor/src/ops.rs`: arithmetic through `std::ops` on references, and broadcasting.
4. `tensor/src/reduce.rs`: reductions along an axis.
5. `tensor/src/matmul.rs`: matrix multiplication, cache-friendly and in parallel with `rayon`.
6. `tensor-derive/src/lib.rs`: a procedural derive macro with `syn` and `quote`.

## A tensor is a flat buffer plus a recipe

Memory is one-dimensional. A 2 × 3 matrix

```text
[[0, 1, 2],
 [3, 4, 5]]
```

has to be stored as six numbers in a row, and the tensor must remember how to find element
`[i, j]` in them. The usual choice, *row-major* or "C order", stores row 0, then row 1:

```text
buffer: 0 1 2 3 4 5
```

Element `[i, j]` is at position `3 * i + 1 * j`. The numbers 3 and 1 are the **strides**: how
far you move in the buffer for one step along each axis. One step down a row skips a whole row
(3 elements); one step along a row moves to the neighbour (1 element).

In general, for a shape `[d0, d1, ..., dk]`, the row-major stride of an axis is the product of
the sizes of all axes after it, and the last axis has stride 1:

```text
shape   [2, 3, 4]
strides [12, 4, 1]      12 = 3 * 4, 4 = 4, 1
```

and element `[i0, i1, ..., ik]` lives at

```text
offset + i0 * strides[0] + i1 * strides[1] + ... + ik * strides[k]
```

The **offset** is where element `[0, 0, ..., 0]` sits. For a fresh tensor it's 0; in
milestone 2 a slice of a bigger tensor will start somewhere in the middle of its buffer.

```rust
fn row_major_strides(shape: &[usize]) -> Vec<usize> {
    let mut strides = vec![0; shape.len()];
    let mut step = 1;
    for (s, &d) in strides.iter_mut().zip(shape).rev() {
        *s = step;
        step *= d;
    }
    strides
}

fn main() {
    let shape = [2, 3, 4];
    let strides = row_major_strides(&shape);
    println!("{strides:?}"); // [12, 4, 1]
    let pos: usize = [1, 2, 3].iter().zip(&strides).map(|(i, s)| i * s).sum();
    println!("[1, 2, 3] is at {pos}"); // 23, the last element
}
```

Note the `zip(...).rev()`: a `Zip` of two slice iterators is double-ended, so you can walk it
from the back, which is the natural direction for a running product.

## Why strides and not just "row-major, always"?

Because changing the strides changes *what the buffer means* without touching it. Swap the two
strides of the 2 × 3 matrix above and you get its 3 × 2 transpose, still over `0 1 2 3 4 5`:

```text
shape [3, 2], strides [1, 3]:   [[0, 3],
                                 [1, 4],
                                 [2, 5]]
```

Transposing a million-element matrix becomes swapping two numbers. Slicing, adding a size-1
axis and broadcasting all work the same way. That is the whole idea of milestone 2, and the
reason the layout is the first thing you build.

## Edge cases worth naming now

- A **scalar** has shape `[]`: zero axes, one element (an empty product is 1).
- An axis of **size 0** makes the tensor empty, however big the other axes are.
- An axis of **size 1** is never stepped along, so its stride doesn't matter. Two tensors can
  be laid out identically yet disagree on that stride; your `is_contiguous` must not care.

## See also

- [NumPy: the N-dimensional array, memory layout](https://numpy.org/doc/stable/reference/arrays.ndarray.html#internal-memory-layout-of-an-ndarray)
- [PyTorch internals](http://blog.ezyang.com/2019/05/pytorch-internals/) by Edward Yang: strides, views and storage explained with pictures
- [`Iterator::zip`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.zip) and [`DoubleEndedIterator`](https://doc.rust-lang.org/std/iter/trait.DoubleEndedIterator.html)
- [Row- and column-major order](https://en.wikipedia.org/wiki/Row-_and_column-major_order)
