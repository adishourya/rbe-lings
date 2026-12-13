//! Milestone 7: your two libraries meet. Move `rbe_tensor::Tensor<f32>`s (part 2) into GPU memory
//! and back, and multiply them with your tiled kernel (milestone 5).
//
// TODO: delete this line once the file is done; it only keeps the starting point warning-free.
#![allow(unused_variables, unused_imports)]

use crate::matmul::matmul_tiled;
use crate::{Gpu, GpuError, GpuTensor};
use rbe_tensor::Tensor;

impl GpuTensor {
    /// Upload `t` to the GPU, with the same shape.
    ///
    /// `t` may be any view: transposed, narrowed, broadcast. A kernel expects a dense row-major
    /// buffer, so what goes to the device must be the elements in *logical* row-major order, not
    /// the tensor's underlying buffer.
    pub fn from_tensor(gpu: &Gpu, t: &Tensor<f32>) -> Result<GpuTensor, GpuError> {
        // TODO: get the elements in logical order, then upload them with `from_host`.
        todo!()
    }

    /// Download into a new (contiguous) `Tensor<f32>` with the same shape.
    pub fn to_tensor(&self) -> Tensor<f32> {
        // TODO: `to_host`, then `Tensor::from_vec`.
        todo!()
    }
}

/// `a @ b` for 2-D tensors, computed on the GPU with your tiled kernel; the result comes back as
/// an ordinary `Tensor<f32>`. Shape errors are reported by `matmul_tiled`.
pub fn matmul_on_gpu(gpu: &Gpu, a: &Tensor<f32>, b: &Tensor<f32>) -> Result<Tensor<f32>, GpuError> {
    // TODO: upload both, multiply, download.
    todo!()
}
