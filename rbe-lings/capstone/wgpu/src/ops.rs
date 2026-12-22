//! Elementwise operations, one invocation per element. Kernels: `shaders/binary.wgsl` (`add`) and
//! `shaders/unary.wgsl` (`scale`, `relu`).

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::{Gpu, GpuError, GpuTensor};

/// The WGSL source of `add`: two inputs, one output.
pub const BINARY: &str = include_str!("../shaders/binary.wgsl");
/// The WGSL source of `scale` and `relu`: one input, one output.
pub const UNARY: &str = include_str!("../shaders/unary.wgsl");

/// Invocations per workgroup. Must match `@workgroup_size` in the shaders.
pub const GROUP: u32 = 256;

/// The fewest workgroups of [`GROUP`] invocations that cover `n` elements, as `[groups, 1, 1]`.
///
/// [`GpuError::TooLarge`] if `n` doesn't fit in a `u32`; [`Gpu::check_groups`] checks the rest.
pub fn groups_1d(gpu: &Gpu, n: usize) -> Result<[u32; 3], GpuError> {
    // TODO: round up to whole workgroups, and check the GPU allows that many.
    todo!()
}

/// `a + b`, elementwise. Both must have the same shape, else [`GpuError::Shape`].
///
/// Get the kernel with `gpu.kernel(BINARY, "add", 2)`, allocate the output with
/// [`GpuTensor::zeros`], and run it with [`Gpu::dispatch`]. The params are `[n, 0, 0, 0]`. Zero
/// workgroups are allowed (nothing runs), so an empty tensor needs no special case.
pub fn add(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: check the shapes, then get the kernel, allocate the output and dispatch.
    todo!()
}

/// `alpha * x`, elementwise. The params are `[n, alpha.to_bits(), 0, 0]`: the kernel's struct
/// declares the second one as `f32`, so it reads the same 32 bits as a float again.
pub fn scale(gpu: &Gpu, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
    // TODO: the same steps, with the `scale` kernel of UNARY and 1 input.
    todo!()
}

/// `max(x, 0)`, elementwise.
pub fn relu(gpu: &Gpu, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
    // TODO: the same again with `relu`. A helper function saves repeating yourself.
    todo!()
}
