//! Milestone 4: reductions.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

use crate::Num;
use crate::tensor::Tensor;

impl<T: Num> Tensor<T> {
    /// The sum of all elements (`ZERO` for an empty tensor).
    pub fn sum(&self) -> T {
        // TODO: fold the elements, starting from `T::ZERO`.
        todo!()
    }

    /// The mean of all elements. Panics on an empty tensor.
    pub fn mean(&self) -> T {
        // TODO: assert non-empty (message containing "empty"); `sum / T::from_usize(numel)`.
        todo!()
    }

    /// The largest element. Panics on an empty tensor.
    pub fn max(&self) -> T {
        // TODO: use `lane_max` on all the elements.
        todo!()
    }

    /// Reduces along `axis`: `f` gets each *lane* (the elements you visit by moving along
    /// `axis` with every other index fixed, in order) and returns one value for it.
    ///
    /// The result has `self`'s shape with `axis` removed, or set to 1 if `keepdim` (so the result
    /// still broadcasts against `self`). An axis of size 0 gives lanes that are empty slices.
    /// Panics if `axis >= ndim`.
    pub fn reduce_axis(&self, axis: usize, keepdim: bool, f: impl Fn(&[T]) -> T) -> Tensor<T> {
        // TODO: assert `axis < ndim` (message containing "out of range"). Trick: `permute`
        //       so `axis` comes last, `to_vec`, and each lane is then a `chunks(len)` of it. `chunks(0)`
        //       panics, so handle an empty axis separately: one `f(&[])` per index of the other axes.
        //       Result shape: `axis` removed, or set to 1 with `keepdim`.
        todo!()
    }

    /// Sums along `axis`. `[[1, 2], [3, 4]].sum_axis(0, false)` is `[4, 6]`.
    pub fn sum_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
        // TODO: `reduce_axis` with a lane sum.
        todo!()
    }

    /// The mean along `axis`. Panics if that axis has size 0.
    pub fn mean_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
        // TODO: assert the axis is non-empty ("empty"); `sum_axis`, then divide by its length.
        todo!()
    }

    /// The maximum along `axis`. Panics if that axis has size 0.
    pub fn max_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
        // TODO: `reduce_axis` with `lane_max`.
        todo!()
    }
}

/// The largest element of a lane. `PartialOrd` rather than `Ord`, because floats aren't totally
/// ordered: a NaN compares false with everything, so it is skipped unless it comes first.
fn lane_max<T: Num>(lane: &[T]) -> T {
    // TODO: panic with a message containing "empty" if `lane` is empty; otherwise keep the
    //       largest with `>` (`PartialOrd`: there is no `Ord` for floats).
    todo!()
}
