//! Elementwise operations, one GPU thread per element. Kernels: `kernels/elementwise.cu`.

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
    let n = u32::try_from(n).expect("too many elements for a 1-D launch");
    LaunchConfig {
        grid_dim: (n.div_ceil(BLOCK_1D), 1, 1),
        block_dim: (BLOCK_1D, 1, 1),
        shared_mem_bytes: 0,
    }
}

/// `a + b`, elementwise. Both tensors must have the same shape (else [`GpuError::Shape`]); the
/// result has that shape too.
///
/// Allocate the output with [`GpuTensor::zeros`], get the kernel with
/// `gpu.function(ELEMENTWISE, "add")`, and launch it on `gpu.stream()` with [`launch_1d`]. Don't
/// launch for empty tensors.
pub fn add(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    if a.shape() != b.shape() {
        return Err(GpuError::Shape(format!(
            "add: shapes {:?} and {:?} differ",
            a.shape(),
            b.shape()
        )));
    }
    let mut out = GpuTensor::zeros(gpu, a.shape())?;
    if out.is_empty() {
        return Ok(out);
    }
    let f = gpu.function(ELEMENTWISE, "add")?;
    let n = a.len() as u32;
    let mut launch = gpu.stream().launch_builder(&f);
    launch
        .arg(a.data())
        .arg(b.data())
        .arg(out.data_mut())
        .arg(&n);
    // SAFETY: the argument list matches the kernel's signature
    // (const float*, const float*, float*, unsigned int), all three buffers hold `n` floats, and
    // the kernel never indexes past `n`.
    unsafe { launch.launch(launch_1d(a.len())) }?;
    Ok(out)
}

/// `alpha * x`, elementwise, with the shape of `x`.
pub fn scale(gpu: &Gpu, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
    let mut out = GpuTensor::zeros(gpu, x.shape())?;
    if out.is_empty() {
        return Ok(out);
    }
    let f = gpu.function(ELEMENTWISE, "scale")?;
    let n = x.len() as u32;
    let mut launch = gpu.stream().launch_builder(&f);
    launch.arg(x.data()).arg(&alpha).arg(out.data_mut()).arg(&n);
    // SAFETY: matches `scale(const float*, float, float*, unsigned int)`; both buffers hold `n`.
    unsafe { launch.launch(launch_1d(x.len())) }?;
    Ok(out)
}

/// `max(x, 0)`, elementwise, with the shape of `x`.
pub fn relu(gpu: &Gpu, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
    let mut out = GpuTensor::zeros(gpu, x.shape())?;
    if out.is_empty() {
        return Ok(out);
    }
    let f = gpu.function(ELEMENTWISE, "relu")?;
    let n = x.len() as u32;
    let mut launch = gpu.stream().launch_builder(&f);
    launch.arg(x.data()).arg(out.data_mut()).arg(&n);
    // SAFETY: matches `relu(const float*, float*, unsigned int)`; both buffers hold `n`.
    unsafe { launch.launch(launch_1d(x.len())) }?;
    Ok(out)
}
