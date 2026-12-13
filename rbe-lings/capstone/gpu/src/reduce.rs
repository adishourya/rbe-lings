//! Reductions: the sum of every element, as a tree in shared memory. Kernel: `kernels/reduce.cu`.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use cudarc::driver::{CudaFunction, CudaSlice, LaunchConfig, PushKernelArg};

use crate::{Gpu, GpuError, GpuTensor};

/// The CUDA C source of the `block_sum` kernel.
pub const REDUCE: &str = include_str!("../kernels/reduce.cu");

/// Threads per block for `block_sum`. The tree needs a power of two.
pub const REDUCE_BLOCK: u32 = 256;

/// The sum of all elements of `x` (0.0 for an empty tensor).
///
/// Launch `block_sum` (get it with `gpu.function(REDUCE, "block_sum")`) with blocks of
/// [`REDUCE_BLOCK`] threads and `REDUCE_BLOCK * 4` bytes of dynamic shared memory: it turns `n`
/// values into `ceil(n / REDUCE_BLOCK)` partial sums. Launch it again on the partial sums until
/// one value is left, then copy that one value to the host.
pub fn sum(gpu: &Gpu, x: &GpuTensor) -> Result<f32, GpuError> {
    // TODO: launch `block_sum` over and over until one partial sum is left, then copy it back.
    todo!()
}
