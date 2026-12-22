//! The sum of every element, as a tree in workgroup memory. Kernel: `shaders/reduce.wgsl`.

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
    if x.is_empty() {
        return Ok(0.0);
    }
    let mut partial = group_sums(gpu, x)?;
    while partial.len() > 1 {
        partial = group_sums(gpu, &partial)?;
    }
    Ok(partial.to_host(gpu)[0])
}

/// One pass: `ceil(x.len() / GROUP)` partial sums.
fn group_sums(gpu: &Gpu, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
    let kernel = gpu.kernel(REDUCE, "group_sum", 1)?;
    let groups = groups_1d(gpu, x.len())?;
    let out = GpuTensor::zeros(gpu, &[x.len().div_ceil(GROUP as usize)])?;
    let params = [x.len() as u32, 0, 0, 0];
    gpu.dispatch(&kernel, params, &[x.buffer()], out.buffer(), groups);
    Ok(out)
}
