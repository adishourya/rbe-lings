//! Matrix multiplication, naive and tiled. Kernels: `kernels/matmul.cu`.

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
    launch_matmul(gpu, "matmul_naive", a, b)
}

/// The same product as [`matmul_naive`], with the shared-memory kernel `matmul_tiled`.
pub fn matmul_tiled(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    launch_matmul(gpu, "matmul_tiled", a, b)
}

/// Both kernels share their signature and launch shape, so one launcher serves both.
fn launch_matmul(
    gpu: &Gpu,
    kernel: &str,
    a: &GpuTensor,
    b: &GpuTensor,
) -> Result<GpuTensor, GpuError> {
    let (m, k, n) = match (a.shape(), b.shape()) {
        (&[m, k], &[k2, n]) if k == k2 => (m, k, n),
        (sa, sb) => {
            return Err(GpuError::Shape(format!(
                "matmul needs (m, k) @ (k, n), got {sa:?} @ {sb:?}"
            )));
        }
    };
    let mut c = GpuTensor::zeros(gpu, &[m, n])?;
    if c.is_empty() {
        return Ok(c);
    }
    let dims = |x: usize| u32::try_from(x).expect("matrix too large");
    let (m, k, n) = (dims(m), dims(k), dims(n));
    let cfg = LaunchConfig {
        grid_dim: (n.div_ceil(TILE), m.div_ceil(TILE), 1),
        block_dim: (TILE, TILE, 1),
        shared_mem_bytes: 0, // the tiled kernel's tiles are static `__shared__` arrays
    };
    let f = gpu.function(MATMUL, kernel)?;
    let mut launch = gpu.stream().launch_builder(&f);
    launch
        .arg(a.data())
        .arg(b.data())
        .arg(c.data_mut())
        .arg(&m)
        .arg(&k)
        .arg(&n);
    // SAFETY: matches `(const float*, const float*, float*, unsigned, unsigned, unsigned)`; the
    // buffers hold m*k, k*n and m*n floats, and the kernels only write inside the m x n result.
    unsafe { launch.launch(cfg) }?;
    Ok(c)
}
