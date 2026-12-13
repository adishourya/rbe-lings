//! Matrix multiplication, naive and tiled. Kernels: `kernels/matmul.cu`.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use cudarc::driver::{LaunchConfig, PushKernelArg};

use crate::{Gpu, GpuError, GpuTensor};

/// The CUDA C source of the `matmul_naive` and `matmul_tiled` kernels.
pub const MATMUL: &str = include_str!("../kernels/matmul.cu");

/// The tile size of `matmul_tiled`: blocks are `TILE x TILE` threads. Must match `TILE` in
/// `kernels/matmul.cu`.
pub const TILE: u32 = 16;

/// `a @ b` for an `m x k` matrix `a` and a `k x n` matrix `b`, with the kernel `matmul_naive`.
///
/// Both tensors must be 2-D with matching inner dimensions, else [`GpuError::Shape`]. The result
/// is `m x n`. Launch a 2-D grid of `TILE x TILE` blocks: x covers the `n` columns, y the `m`
/// rows. Don't launch when the result is empty (but `k == 0` is fine: the result is all zeros).
pub fn matmul_naive(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: check the shapes, allocate the m x n result, launch `matmul_naive` on a 2-D grid.
    todo!()
}

/// The same product as [`matmul_naive`], with the shared-memory kernel `matmul_tiled`.
pub fn matmul_tiled(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: the same as matmul_naive, launching `matmul_tiled` with TILE x TILE blocks.
    todo!()
}
