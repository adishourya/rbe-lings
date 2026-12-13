//! `GpuTensor`: a block of `f32`s in device memory plus a shape.

use std::fmt;

use cudarc::driver::CudaSlice;

use crate::{Gpu, GpuError};

/// The number of elements of a tensor of this shape: the product of the dimensions (1 for the
/// scalar shape `[]`). (Given.)
pub fn numel(shape: &[usize]) -> usize {
    shape.iter().product()
}

/// A dense, row-major tensor of `f32` whose data lives on the GPU.
///
/// Only the data is on the device; the shape is ordinary host metadata.
pub struct GpuTensor {
    data: CudaSlice<f32>,
    shape: Vec<usize>,
}

impl GpuTensor {
    /// Copies `data` to the device as a tensor of shape `shape`.
    ///
    /// Returns [`GpuError::Shape`] if `data.len()` isn't `numel(shape)`. Copy with
    /// [`CudaStream::clone_htod`](cudarc::driver::CudaStream::clone_htod) on `gpu.stream()`.
    pub fn from_host(gpu: &Gpu, data: &[f32], shape: &[usize]) -> Result<GpuTensor, GpuError> {
        if data.len() != numel(shape) {
            return Err(GpuError::Shape(format!(
                "{} values don't fill shape {shape:?} ({} elements)",
                data.len(),
                numel(shape)
            )));
        }
        let data = gpu.stream().clone_htod(data)?;
        Ok(GpuTensor {
            data,
            shape: shape.to_vec(),
        })
    }

    /// A tensor of shape `shape` filled with zeros, allocated directly on the device (no host
    /// buffer, no copy): use [`CudaStream::alloc_zeros`](cudarc::driver::CudaStream::alloc_zeros).
    pub fn zeros(gpu: &Gpu, shape: &[usize]) -> Result<GpuTensor, GpuError> {
        let data = gpu.stream().alloc_zeros(numel(shape))?;
        Ok(GpuTensor {
            data,
            shape: shape.to_vec(),
        })
    }

    /// Copies the data back to the host, in row-major order.
    ///
    /// The copy waits for all work queued before it on the stream, so the result includes every
    /// kernel launched so far. Panics if the driver reports an error.
    pub fn to_host(&self) -> Vec<f32> {
        // A slice remembers the stream it was allocated on; copying on that same stream orders the
        // copy after every kernel that wrote to it.
        self.data
            .stream()
            .clone_dtoh(&self.data)
            .expect("copying a tensor back from the GPU failed")
    }

    /// The same data seen with another shape: no copy, no kernel, only new metadata.
    ///
    /// Returns [`GpuError::Shape`] if the new shape has a different number of elements.
    pub fn reshape(self, shape: &[usize]) -> Result<GpuTensor, GpuError> {
        if numel(shape) != self.len() {
            return Err(GpuError::Shape(format!(
                "can't reshape {:?} ({} elements) to {shape:?}",
                self.shape,
                self.len()
            )));
        }
        Ok(GpuTensor {
            data: self.data,
            shape: shape.to_vec(),
        })
    }

    /// The shape. (Given.)
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// The number of elements. (Given.)
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Whether the tensor has no elements. (Given.)
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The device buffer, to pass to a kernel. (Given.)
    pub fn data(&self) -> &CudaSlice<f32> {
        &self.data
    }

    /// The device buffer, mutably, to pass to a kernel as an output. (Given.)
    pub fn data_mut(&mut self) -> &mut CudaSlice<f32> {
        &mut self.data
    }
}

impl fmt::Debug for GpuTensor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuTensor")
            .field("shape", &self.shape)
            .field("len", &self.len())
            .finish_non_exhaustive()
    }
}
