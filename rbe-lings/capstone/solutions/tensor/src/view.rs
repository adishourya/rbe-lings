//! Milestone 2: views. Every function here except `contiguous` (and `reshape` of a
//! non-contiguous tensor) returns a tensor that shares `self`'s buffer and allocates nothing:
//! a view only changes `offset`, `shape` and `strides`.

use std::sync::Arc;

use crate::tensor::{MAX_DIMS, Tensor, row_major_strides};

impl<T> Tensor<T> {
    /// The same elements with the axes reordered: axis `i` of the result is axis `axes[i]` of
    /// `self`. `permute(&[1, 0])` of a matrix is its transpose.
    ///
    /// Panics if `axes` is not a permutation of `0..ndim`.
    pub fn permute(&self, axes: &[usize]) -> Tensor<T> {
        let mut seen = [false; MAX_DIMS];
        let valid = axes.len() == self.ndim
            && axes
                .iter()
                .all(|&a| a < self.ndim && !std::mem::replace(&mut seen[a], true));
        assert!(
            valid,
            "permute: {axes:?} is not a permutation of 0..{}",
            self.ndim
        );
        let mut t = self.clone();
        for (i, &a) in axes.iter().enumerate() {
            t.shape[i] = self.shape[a];
            t.strides[i] = self.strides[a];
        }
        t
    }

    /// Swaps axes `a` and `b`. Panics if either is out of range.
    pub fn transpose(&self, a: usize, b: usize) -> Tensor<T> {
        assert!(
            a < self.ndim && b < self.ndim,
            "transpose: axes {a} and {b} out of range for {} dimensions",
            self.ndim
        );
        let mut t = self.clone();
        t.shape.swap(a, b);
        t.strides.swap(a, b);
        t
    }

    /// The transpose of a matrix. Panics unless `ndim == 2`.
    pub fn t(&self) -> Tensor<T> {
        assert_eq!(
            self.ndim,
            2,
            "t() needs a 2-D tensor, shape is {:?}",
            self.shape()
        );
        self.transpose(0, 1)
    }

    /// The elements `start..start + len` along `axis`, all other axes kept whole (Python's
    /// `t[:, start:start+len]` for `axis == 1`). Panics if the range doesn't fit.
    pub fn narrow(&self, axis: usize, start: usize, len: usize) -> Tensor<T> {
        assert!(axis < self.ndim, "narrow: axis {axis} out of range");
        assert!(
            start + len <= self.shape[axis],
            "narrow: {start}..{} out of bounds for axis {axis} of size {}",
            start + len,
            self.shape[axis]
        );
        let mut t = self.clone();
        // Moving the start is just moving the offset; the strides don't change.
        t.offset += start * self.strides[axis];
        t.shape[axis] = len;
        t
    }

    /// The slice at `index` along `axis`, with that axis removed (`t[i]` for `axis == 0`).
    /// Panics if `index` is out of bounds.
    pub fn select(&self, axis: usize, index: usize) -> Tensor<T> {
        assert!(axis < self.ndim, "select: axis {axis} out of range");
        assert!(
            index < self.shape[axis],
            "select: index {index} out of bounds for axis {axis} of size {}",
            self.shape[axis]
        );
        let mut t = self.narrow(axis, index, 1);
        remove_axis(&mut t, axis);
        t
    }

    /// Inserts an axis of size 1 at position `axis` (`0..=ndim`).
    /// Panics if `axis > ndim` or the tensor already has `MAX_DIMS` axes.
    pub fn unsqueeze(&self, axis: usize) -> Tensor<T> {
        assert!(axis <= self.ndim, "unsqueeze: axis {axis} out of range");
        assert!(
            self.ndim < MAX_DIMS,
            "unsqueeze: already {MAX_DIMS} dimensions"
        );
        let mut t = self.clone();
        t.ndim += 1;
        // Shift everything from `axis` on one place to the right.
        t.shape.copy_within(axis..self.ndim, axis + 1);
        t.strides.copy_within(axis..self.ndim, axis + 1);
        // A size-1 axis is never stepped along, so any stride works; this one keeps a
        // contiguous tensor's strides row-major.
        t.shape[axis] = 1;
        t.strides[axis] = if axis < self.ndim {
            self.shape[axis] * self.strides[axis]
        } else {
            1
        };
        t
    }

    /// Removes `axis`, which must have size 1. Panics otherwise.
    pub fn squeeze(&self, axis: usize) -> Tensor<T> {
        assert!(
            axis < self.ndim && self.shape[axis] == 1,
            "squeeze: axis {axis} of shape {:?} isn't of size 1",
            self.shape()
        );
        let mut t = self.clone();
        remove_axis(&mut t, axis);
        t
    }
}

/// Drops `axis` from a layout, shifting the later axes left. Given.
fn remove_axis<T>(t: &mut Tensor<T>, axis: usize) {
    t.shape.copy_within(axis + 1..t.ndim, axis);
    t.strides.copy_within(axis + 1..t.ndim, axis);
    t.ndim -= 1;
    t.shape[t.ndim] = 0;
    t.strides[t.ndim] = 0;
}

impl<T: Copy> Tensor<T> {
    /// A contiguous tensor with the same shape and elements: `self.clone()` (no allocation) if
    /// `self` is already contiguous, otherwise a fresh row-major copy.
    pub fn contiguous(&self) -> Tensor<T> {
        if self.is_contiguous() {
            self.clone()
        } else {
            Tensor::from_vec(self.to_vec(), self.shape())
        }
    }

    /// The same elements in row-major order, with a new shape of the same size. A view
    /// (no allocation) if `self` is contiguous, otherwise it copies first.
    ///
    /// Panics if the number of elements differs.
    pub fn reshape(&self, shape: &[usize]) -> Tensor<T> {
        let numel: usize = shape.iter().product();
        assert_eq!(
            numel,
            self.numel(),
            "reshape: can't reshape {:?} ({} elements) into {shape:?} ({numel} elements)",
            self.shape(),
            self.numel()
        );
        // A transposed tensor's row-major order doesn't match its memory order, so no choice of
        // strides can describe the reshaped result: copy into row-major order first.
        let t = self.contiguous();
        let strides = row_major_strides(shape);
        Tensor::from_parts(
            Arc::clone(&t.data),
            t.offset,
            shape,
            &strides[..shape.len()],
        )
    }
}
