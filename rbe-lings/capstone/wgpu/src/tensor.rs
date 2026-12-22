//! `GpuTensor`: a block of `f32`s in GPU memory plus a shape.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use std::fmt;

use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode};

use crate::{Gpu, GpuError};

/// The number of elements of a tensor of this shape: the product of the dimensions (1 for the
/// scalar shape `[]`). (Given.)
pub fn numel(shape: &[usize]) -> usize {
    shape.iter().product()
}

/// A dense, row-major tensor of `f32` whose data lives in GPU memory.
///
/// Only the data is on the GPU; the shape is ordinary data on the CPU side.
pub struct GpuTensor {
    buffer: Buffer,
    shape: Vec<usize>,
}

impl GpuTensor {
    /// A tensor of shape `shape` filled with zeros. (Given.)
    ///
    /// wgpu clears every new buffer, so there's nothing to copy.
    pub fn zeros(gpu: &Gpu, shape: &[usize]) -> Result<GpuTensor, GpuError> {
        // A buffer that a kernel uses can't be empty, so an empty tensor still gets 4 bytes.
        let size = (numel(shape) * size_of::<f32>()).max(4) as u64;
        let limits = gpu.device().limits();
        // The limit's integer type has changed between wgpu versions; u64 fits them all.
        #[allow(clippy::useless_conversion)]
        let max = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size.into());
        if size > max {
            return Err(GpuError::TooLarge(format!(
                "a tensor of shape {shape:?} needs {size} bytes, but one buffer holds {max}"
            )));
        }
        let buffer = gpu.device().create_buffer(&BufferDescriptor {
            label: None,
            size,
            // What the buffer will be used for: by kernels, and at both ends of a copy.
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(GpuTensor {
            buffer,
            shape: shape.to_vec(),
        })
    }

    /// Copies `data` to the GPU as a tensor of shape `shape`.
    ///
    /// Returns [`GpuError::Shape`] if `data.len()` isn't `numel(shape)`. Start from
    /// [`GpuTensor::zeros`], then write to its buffer with `gpu.queue().write_buffer(..)`, which
    /// takes bytes: [`bytemuck::cast_slice`] views the floats that way.
    pub fn from_host(gpu: &Gpu, data: &[f32], shape: &[usize]) -> Result<GpuTensor, GpuError> {
        // TODO: check the length against the shape, then write `data` into a new buffer.
        todo!()
    }

    /// Copies the data back to the CPU, in row-major order. Waits for every kernel submitted so
    /// far, so the result includes their work.
    ///
    /// The CPU can't read a kernel's buffer directly. So:
    ///
    /// 1. create a *staging* buffer of the same size (`self.buffer.size()`), with usage
    ///    `MAP_READ | COPY_DST`;
    /// 2. record a `copy_buffer_to_buffer` into it with a command encoder, and submit that;
    /// 3. ask to map it: `staging.map_async(MapMode::Read, .., callback)`. The callback gets a
    ///    `Result` you can `unwrap`;
    /// 4. wait with [`Gpu::synchronize`]: after that it's mapped;
    /// 5. read `staging.get_mapped_range(..)` as `f32`s, and take only `self.len()` of them (an
    ///    empty tensor's buffer isn't empty).
    pub fn to_host(&self, gpu: &Gpu) -> Vec<f32> {
        // TODO: copy into a staging buffer, map it, wait, and read it.
        todo!()
    }

    /// The same data seen with another shape: no copy, no kernel, only a new shape.
    ///
    /// Returns [`GpuError::Shape`] if the new shape has a different number of elements.
    pub fn reshape(self, shape: &[usize]) -> Result<GpuTensor, GpuError> {
        // TODO: check the element count, then keep the buffer and swap the shape.
        todo!()
    }

    /// The shape. (Given.)
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// The number of elements. (Given.)
    pub fn len(&self) -> usize {
        numel(&self.shape)
    }

    /// Whether the tensor has no elements. (Given.)
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The GPU buffer, to pass to a kernel. (Given.)
    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }
}

impl fmt::Debug for GpuTensor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuTensor")
            .field("shape", &self.shape)
            .finish_non_exhaustive()
    }
}
