//! Milestone 4: reductions.

use crate::Num;
use crate::tensor::Tensor;

impl<T: Num> Tensor<T> {
    /// The sum of all elements (`ZERO` for an empty tensor).
    pub fn sum(&self) -> T {
        self.to_vec().into_iter().fold(T::ZERO, |acc, x| acc + x)
    }

    /// The mean of all elements. Panics on an empty tensor.
    pub fn mean(&self) -> T {
        assert!(self.numel() > 0, "mean of an empty tensor");
        self.sum() / T::from_usize(self.numel())
    }

    /// The largest element. Panics on an empty tensor.
    pub fn max(&self) -> T {
        lane_max(&self.to_vec())
    }

    /// Reduces along `axis`: `f` gets each *lane* (the elements you visit by moving along
    /// `axis` with every other index fixed, in order) and returns one value for it.
    ///
    /// The result has `self`'s shape with `axis` removed, or set to 1 if `keepdim` (so the result
    /// still broadcasts against `self`). An axis of size 0 gives lanes that are empty slices.
    /// Panics if `axis >= ndim`.
    pub fn reduce_axis(&self, axis: usize, keepdim: bool, f: impl Fn(&[T]) -> T) -> Tensor<T> {
        assert!(
            axis < self.ndim(),
            "axis {axis} out of range for shape {:?}",
            self.shape()
        );
        // Move `axis` to the end; then each lane is one contiguous chunk of the row-major copy.
        let mut axes: Vec<usize> = (0..self.ndim()).filter(|&a| a != axis).collect();
        axes.push(axis);
        let moved = self.permute(&axes).to_vec();
        let len = self.shape()[axis];
        let out: Vec<T> = if len == 0 {
            // `chunks(0)` panics, and there are still lanes to report: one per index of the
            // other axes, each of them empty.
            let lanes: usize = axes[..axes.len() - 1]
                .iter()
                .map(|&a| self.shape()[a])
                .product();
            (0..lanes).map(|_| f(&[])).collect()
        } else {
            moved.chunks(len).map(&f).collect()
        };
        let mut shape = self.shape().to_vec();
        if keepdim {
            shape[axis] = 1;
        } else {
            shape.remove(axis);
        }
        Tensor::from_vec(out, &shape)
    }

    /// Sums along `axis`. `[[1, 2], [3, 4]].sum_axis(0, false)` is `[4, 6]`.
    pub fn sum_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
        self.reduce_axis(axis, keepdim, |lane| {
            lane.iter().fold(T::ZERO, |acc, &x| acc + x)
        })
    }

    /// The mean along `axis`. Panics if that axis has size 0.
    pub fn mean_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
        assert!(
            axis < self.ndim() && self.shape()[axis] > 0,
            "mean_axis: axis {axis} of shape {:?} is empty or out of range",
            self.shape()
        );
        let n = T::from_usize(self.shape()[axis]);
        self.sum_axis(axis, keepdim).map(|s| s / n)
    }

    /// The maximum along `axis`. Panics if that axis has size 0.
    pub fn max_axis(&self, axis: usize, keepdim: bool) -> Tensor<T> {
        self.reduce_axis(axis, keepdim, lane_max)
    }
}

/// The largest element of a lane. `PartialOrd` rather than `Ord`, because floats aren't totally
/// ordered: a NaN compares false with everything, so it is skipped unless it comes first.
fn lane_max<T: Num>(lane: &[T]) -> T {
    let (&first, rest) = lane.split_first().expect("max of an empty tensor or axis");
    rest.iter()
        .fold(first, |best, &x| if x > best { x } else { best })
}
