//! The sum of every element, as a tree in workgroup memory. Kernel: `shaders/reduce.wgsl`.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::ops::{GROUP, groups_1d};
use crate::{Gpu, GpuError, GpuTensor};

/// The WGSL source of the `group_sum` kernel.
pub const REDUCE: &str = include_str!("../shaders/reduce.wgsl");

/// The sum of all elements of `x` (0.0 for an empty tensor).
///
/// `group_sum` (one input, params `[n, 0, 0, 0]`) turns `n` values into one partial sum per
/// workgroup of [`GROUP`]. Run it again on the partial sums until one value is left, then copy
/// that value to the CPU. The data stays on the GPU between passes.
pub fn sum(gpu: &Gpu, x: &GpuTensor) -> Result<f32, GpuError> {
    // TODO: run `group_sum` until one partial sum is left.
    todo!()
}
