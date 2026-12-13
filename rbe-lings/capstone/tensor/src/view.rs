//! Milestone 2: views. Every function here except `contiguous` (and `reshape` of a
//! non-contiguous tensor) returns a tensor that shares `self`'s buffer and allocates nothing:
//! a view only changes `offset`, `shape` and `strides`.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

use std::sync::Arc;

use crate::tensor::{MAX_DIMS, Tensor, row_major_strides};

impl<T> Tensor<T> {
    /// The same elements with the axes reordered: axis `i` of the result is axis `axes[i]` of
    /// `self`. `permute(&[1, 0])` of a matrix is its transpose.
    ///
    /// Panics if `axes` is not a permutation of `0..ndim`.
    pub fn permute(&self, axes: &[usize]) -> Tensor<T> {
        // TODO: check `axes` is a permutation of 0..ndim (message containing "permutation"), then
        //       clone `self` and set `shape[i] = self.shape[axes[i]]`, same for strides. No data moves.
        todo!()
    }

    /// Swaps axes `a` and `b`. Panics if either is out of range.
    pub fn transpose(&self, a: usize, b: usize) -> Tensor<T> {
        // TODO: clone and swap the two axes' shape and stride entries.
        todo!()
    }

    /// The transpose of a matrix. Panics unless `ndim == 2`.
    pub fn t(&self) -> Tensor<T> {
        // TODO: assert `ndim == 2` (message containing "t()"), then `transpose(0, 1)`.
        todo!()
    }

    /// The elements `start..start + len` along `axis`, all other axes kept whole (Python's
    /// `t[:, start:start+len]` for `axis == 1`). Panics if the range doesn't fit.
    pub fn narrow(&self, axis: usize, start: usize, len: usize) -> Tensor<T> {
        // TODO: check bounds (message containing "out of bounds"); the view starts
        //       `start * strides[axis]` further into the buffer and has size `len` along `axis`.
        todo!()
    }

    /// The slice at `index` along `axis`, with that axis removed (`t[i]` for `axis == 0`).
    /// Panics if `index` is out of bounds.
    pub fn select(&self, axis: usize, index: usize) -> Tensor<T> {
        // TODO: check bounds ("out of bounds"); narrow to one element, then drop the axis
        //       (`remove_axis` below is given).
        todo!()
    }

    /// Inserts an axis of size 1 at position `axis` (`0..=ndim`).
    /// Panics if `axis > ndim` or the tensor already has `MAX_DIMS` axes.
    pub fn unsqueeze(&self, axis: usize) -> Tensor<T> {
        // TODO: shift shape/strides right from `axis` (`copy_within`), put size 1 there.
        //       A size-1 axis is never stepped along, so its stride is free: pick one that keeps a
        //       contiguous tensor's strides row-major (`shape[axis] * strides[axis]` of the old axis, or 1 at the end).
        todo!()
    }

    /// Removes `axis`, which must have size 1. Panics otherwise.
    pub fn squeeze(&self, axis: usize) -> Tensor<T> {
        // TODO: assert the axis has size 1 (message containing "squeeze"), then `remove_axis`.
        todo!()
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
        // TODO: `self.clone()` if already contiguous, else `from_vec(self.to_vec(), shape)`.
        todo!()
    }

    /// The same elements in row-major order, with a new shape of the same size. A view
    /// (no allocation) if `self` is contiguous, otherwise it copies first.
    ///
    /// Panics if the number of elements differs.
    pub fn reshape(&self, shape: &[usize]) -> Tensor<T> {
        // TODO: assert the element counts match (message containing "reshape"). Make it
        //       contiguous (free if it already is), then build a view over the same buffer and offset with
        //       the new shape and its row-major strides (`Tensor::from_parts`).
        todo!()
    }
}
