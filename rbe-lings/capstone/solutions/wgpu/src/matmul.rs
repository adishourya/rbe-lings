//! Matrix multiplication, naive and tiled. Kernels: `shaders/matmul.wgsl`.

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
    run(gpu, "matmul_naive", a, b)
}

/// The same product, with the workgroup-memory kernel `matmul_tiled`.
pub fn matmul_tiled(gpu: &Gpu, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    run(gpu, "matmul_tiled", a, b)
}

/// Both kernels take the same buffers and params, so one function runs either.
fn run(gpu: &Gpu, name: &'static str, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
    let (m, k, n) = match (a.shape(), b.shape()) {
        (&[m, k], &[k2, n]) if k == k2 => (m, k, n),
        (sa, sb) => {
            return Err(GpuError::Shape(format!(
                "matmul needs (m, k) @ (k, n), got {sa:?} @ {sb:?}"
            )));
        }
    };
    let kernel = gpu.kernel(MATMUL, name, 2)?;
    let dim = |x: usize| u32::try_from(x).map_err(|_| GpuError::TooLarge(format!("size {x}")));
    let params = [dim(m)?, dim(k)?, dim(n)?, 0];
    let groups = [params[2].div_ceil(TILE), params[0].div_ceil(TILE), 1];
    gpu.check_groups(groups)?;
    let out = GpuTensor::zeros(gpu, &[m, n])?;
    gpu.dispatch(
        &kernel,
        params,
        &[a.buffer(), b.buffer()],
        out.buffer(),
        groups,
    );
    Ok(out)
}
