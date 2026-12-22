//! Matrix multiplication, naive and tiled. Kernels: `shaders/matmul.wgsl`.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::{Gpu, GpuError, GpuTensor};

/// The WGSL source of the `matmul_naive` and `matmul_tiled` kernels.
pub const MATMUL: &str = include_str!("../shaders/matmul.wgsl");

/// Workgroups are `TILE x TILE` invocations. Must match `TILE` in `shaders/matmul.wgsl`.
pub const TILE: u32 = 16;

/// `a @ b` for an `m x k` matrix `a` and a `k x n` matrix `b`, with the kernel `matmul_naive`.
///
/// Both must be 2-D with matching inner dimensions, else [`GpuError::Shape`]. The params are
/// `[m, k, n, 0]`. Use enough `TILE x TILE` workgroups to cover the `n` columns in x and the `m`
/// rows in y.
pub fn matmul_naive(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: check the shapes, work out the workgroups, dispatch `matmul_naive`.
    todo!()
}

/// The same product, with the workgroup-memory kernel `matmul_tiled`.
pub fn matmul_tiled(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: the same with the `matmul_tiled` kernel: share the code.
    todo!()
}
