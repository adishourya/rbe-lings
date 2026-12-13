//! Milestone 7: your two libraries meet. Move `rbe_tensor::Tensor<f32>`s (part 2) into GPU memory
//! and back, and multiply them with your tiled kernel (milestone 5).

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
        // A contiguous tensor could be uploaded straight from its buffer without a copy; for a
        // view, `to_vec` walks the strides and gathers the elements in logical order. Uploading
        // `as_slice()` of a transposed view would silently send the untransposed data.
        match t.as_slice() {
            Some(dense) => GpuTensor::from_host(gpu, dense, t.shape()),
            None => GpuTensor::from_host(gpu, &t.to_vec(), t.shape()),
        }
    }

    /// Download into a new (contiguous) `Tensor<f32>` with the same shape.
    pub fn to_tensor(&self) -> Tensor<f32> {
        Tensor::from_vec(self.to_host(), self.shape())
    }
}

/// `a @ b` for 2-D tensors, computed on the GPU with your tiled kernel; the result comes back as
/// an ordinary `Tensor<f32>`. Shape errors are reported by `matmul_tiled`.
pub fn matmul_on_gpu(gpu: &Gpu, a: &Tensor<f32>, b: &Tensor<f32>) -> Result<Tensor<f32>, GpuError> {
    let a = GpuTensor::from_tensor(gpu, a)?;
    let b = GpuTensor::from_tensor(gpu, b)?;
    Ok(matmul_tiled(gpu, &a, &b)?.to_tensor())
}
