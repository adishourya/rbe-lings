//! Reductions: the sum of every element, as a tree in shared memory. Kernel: `kernels/reduce.cu`.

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
    if x.is_empty() {
        return Ok(0.0);
    }
    let f = gpu.function(REDUCE, "block_sum")?;
    // Each pass shrinks the data by a factor of REDUCE_BLOCK: a million floats take three passes
    // (1_000_000 -> 3907 -> 16 -> 1), with all the data staying on the device.
    let mut partial = block_sums(gpu, &f, x.data())?;
    while partial.len() > 1 {
        partial = block_sums(gpu, &f, &partial)?;
    }
    Ok(gpu.stream().clone_dtoh(&partial)?[0])
}

/// One pass of the reduction: `ceil(len / REDUCE_BLOCK)` partial sums of `input`.
fn block_sums(
    gpu: &Gpu,
    f: &CudaFunction,
    input: &CudaSlice<f32>,
) -> Result<CudaSlice<f32>, GpuError> {
    let n = u32::try_from(input.len()).expect("too many elements to reduce");
    let blocks = n.div_ceil(REDUCE_BLOCK);
    let mut partial = gpu.stream().alloc_zeros::<f32>(blocks as usize)?;
    let cfg = LaunchConfig {
        grid_dim: (blocks, 1, 1),
        block_dim: (REDUCE_BLOCK, 1, 1),
        shared_mem_bytes: REDUCE_BLOCK * size_of::<f32>() as u32,
    };
    let mut launch = gpu.stream().launch_builder(f);
    launch.arg(input).arg(&mut partial).arg(&n);
    // SAFETY: matches `block_sum(const float*, float*, unsigned int)`; `input` holds `n` floats,
    // `partial` one per block, and the shared memory holds one float per thread.
    unsafe { launch.launch(cfg) }?;
    Ok(partial)
}
