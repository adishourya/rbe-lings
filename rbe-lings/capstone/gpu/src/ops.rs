//! Elementwise operations, one GPU thread per element. Kernels: `kernels/elementwise.cu`.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use cudarc::driver::{LaunchConfig, PushKernelArg};

use crate::{Gpu, GpuError, GpuTensor};

/// The CUDA C source of the elementwise kernels `add`, `scale` and `relu`.
pub const ELEMENTWISE: &str = include_str!("../kernels/elementwise.cu");

/// Threads per block for 1-D launches: a multiple of the warp size (32).
pub const BLOCK_1D: u32 = 256;

/// A 1-D launch configuration covering `n` elements with blocks of [`BLOCK_1D`] threads.
///
/// `block_dim` is `(BLOCK_1D, 1, 1)`; `grid_dim` is `(blocks, 1, 1)` with the *smallest* number of
/// blocks that gives at least `n` threads (0 blocks for `n == 0`: callers must not launch then);
/// no dynamic shared memory.
///
/// Panics if `n` doesn't fit in a `u32` (the kernels index with `unsigned int`).
pub fn launch_1d(n: usize) -> LaunchConfig {
    // TODO: the fewest blocks of BLOCK_1D threads that cover `n` elements.
    todo!()
}

/// `a + b`, elementwise. Both tensors must have the same shape (else [`GpuError::Shape`]); the
/// result has that shape too.
///
/// Allocate the output with [`GpuTensor::zeros`], get the kernel with
/// `gpu.function(ELEMENTWISE, "add")`, and launch it on `gpu.stream()` with [`launch_1d`]. Don't
/// launch for empty tensors.
pub fn add(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: check the shapes, allocate the output, launch the `add` kernel.
    todo!()
}

/// `alpha * x`, elementwise, with the shape of `x`.
pub fn scale(gpu: &Gpu, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
    // TODO: allocate the output and launch the `scale` kernel.
    todo!()
}

/// `max(x, 0)`, elementwise, with the shape of `x`.
pub fn relu(gpu: &Gpu, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: allocate the output and launch the `relu` kernel.
    todo!()
}
