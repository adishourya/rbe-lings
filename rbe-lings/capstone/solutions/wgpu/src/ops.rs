//! Elementwise operations, one invocation per element. Kernels: `shaders/binary.wgsl` (`add`) and
//! `shaders/unary.wgsl` (`scale`, `relu`).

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
    let n = u32::try_from(n).map_err(|_| GpuError::TooLarge(format!("{n} elements")))?;
    let groups = [n.div_ceil(GROUP), 1, 1];
    gpu.check_groups(groups)?;
    Ok(groups)
}

/// `a + b`, elementwise. Both must have the same shape, else [`GpuError::Shape`].
///
/// Get the kernel with `gpu.kernel(BINARY, "add", 2)`, allocate the output with
/// [`GpuTensor::zeros`], and run it with [`Gpu::dispatch`]. The params are `[n, 0, 0, 0]`. Zero
/// workgroups are allowed (nothing runs), so an empty tensor needs no special case.
pub fn add(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    if a.shape() != b.shape() {
        return Err(GpuError::Shape(format!(
            "can't add {:?} and {:?}",
            a.shape(),
            b.shape()
        )));
    }
    let kernel = gpu.kernel(BINARY, "add", 2)?;
    let groups = groups_1d(gpu, a.len())?;
    let out = GpuTensor::zeros(gpu, a.shape())?;
    let params = [a.len() as u32, 0, 0, 0];
    gpu.dispatch(
        &kernel,
        params,
        &[a.buffer(), b.buffer()],
        out.buffer(),
        groups,
    );
    Ok(out)
}

/// `alpha * x`, elementwise. The params are `[n, alpha.to_bits(), 0, 0]`: the kernel's struct
/// declares the second one as `f32`, so it reads the same 32 bits as a float again.
pub fn scale(gpu: &Gpu, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
    unary(gpu, "scale", x, alpha)
}

/// `max(x, 0)`, elementwise.
pub fn relu(gpu: &Gpu, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
    unary(gpu, "relu", x, 0.0)
}

fn unary(gpu: &Gpu, name: &'static str, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
    let kernel = gpu.kernel(UNARY, name, 1)?;
    let groups = groups_1d(gpu, x.len())?;
    let out = GpuTensor::zeros(gpu, x.shape())?;
    let params = [x.len() as u32, alpha.to_bits(), 0, 0];
    gpu.dispatch(&kernel, params, &[x.buffer()], out.buffer(), groups);
    Ok(out)
}
