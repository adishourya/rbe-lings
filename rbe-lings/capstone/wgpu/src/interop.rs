//! Milestone 5: your two libraries meet. Move `rbe_tensor::Tensor<f32>`s into GPU memory and back,
//! and multiply them with your tiled kernel.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::matmul::matmul_tiled;
use crate::{Gpu, GpuError, GpuTensor};
use rbe_tensor::Tensor;

impl GpuTensor {
    /// Uploads `t`, keeping its shape.
    ///
    /// `t` may be any view: transposed, narrowed, broadcast. A kernel expects a dense row-major
    /// buffer, so upload the elements in *logical* order, not the tensor's underlying buffer.
    pub fn from_tensor(gpu: &Gpu, t: &Tensor<f32>) -> Result<GpuTensor, GpuError> {
        // TODO: upload the elements in logical order.
        todo!()
    }

    /// Downloads into a new `Tensor<f32>` with the same shape.
    pub fn to_tensor(&self, gpu: &Gpu) -> Tensor<f32> {
        // TODO: download and wrap in a Tensor.
        todo!()
    }
}

/// `a @ b` for 2-D tensors, computed on the GPU with your tiled kernel. Shape errors are reported
/// by `matmul_tiled`.
pub fn matmul_on_gpu(gpu: &Gpu, a: &Tensor<f32>, b: &Tensor<f32>) -> Result<Tensor<f32>, GpuError> {
    // TODO: upload both, multiply, download.
    todo!()
}
