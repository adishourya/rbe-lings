//! One set of operations, two places to run them: the [`Backend`] trait, implemented by [`Cpu`]
//! (plain Rust loops) and [`Cuda`] (the kernels of the earlier milestones).

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::tensor::numel;
use crate::{Gpu, GpuError, GpuTensor, matmul, ops, reduce};

/// The operations a tensor backend provides. (Given.)
///
/// Code written against `B: Backend` runs unchanged on any backend. Each backend picks its own
/// tensor type: data in host memory for the CPU, in device memory for CUDA.
pub trait Backend {
    /// This backend's tensor type.
    type Tensor;

    /// A short name for messages, e.g. `"cpu"`.
    fn name(&self) -> &'static str;
    /// A tensor of shape `shape` holding `data` (row-major). [`GpuError::Shape`] if the length is
    /// wrong.
    fn tensor(&self, data: &[f32], shape: &[usize]) -> Result<Self::Tensor, GpuError>;
    /// The data, row-major, in host memory.
    fn to_host(&self, t: &Self::Tensor) -> Vec<f32>;
    /// The shape of `t`.
    fn shape<'t>(&self, t: &'t Self::Tensor) -> &'t [usize];
    /// `a + b` elementwise (same shapes).
    fn add(&self, a: &Self::Tensor, b: &Self::Tensor) -> Result<Self::Tensor, GpuError>;
    /// `alpha * x` elementwise.
    fn scale(&self, x: &Self::Tensor, alpha: f32) -> Result<Self::Tensor, GpuError>;
    /// `max(x, 0)` elementwise.
    fn relu(&self, x: &Self::Tensor) -> Result<Self::Tensor, GpuError>;
    /// `(m, k) @ (k, n) -> (m, n)`.
    fn matmul(&self, a: &Self::Tensor, b: &Self::Tensor) -> Result<Self::Tensor, GpuError>;
    /// The sum of all elements.
    fn sum(&self, x: &Self::Tensor) -> Result<f32, GpuError>;
}

/// A tensor in host memory: row-major data plus shape. (Given.)
#[derive(Clone, Debug, PartialEq)]
pub struct CpuTensor {
    pub data: Vec<f32>,
    pub shape: Vec<usize>,
}

/// The reference backend: plain loops on the CPU. (Given.)
#[derive(Clone, Copy, Debug, Default)]
pub struct Cpu;

/// The GPU backend: every operation is one of this crate's kernels. (Given.)
pub struct Cuda {
    pub gpu: Gpu,
}

impl Cuda {
    /// Opens the GPU. (Given.)
    pub fn new() -> Result<Cuda, GpuError> {
        Ok(Cuda { gpu: Gpu::new()? })
    }
}

/// Implement every method with ordinary loops / iterators over `CpuTensor::data`, returning the
/// same errors the GPU functions return for bad shapes.
impl Backend for Cpu {
    type Tensor = CpuTensor;

    fn name(&self) -> &'static str {
        // TODO: return "cpu".
        todo!()
    }

    fn tensor(&self, data: &[f32], shape: &[usize]) -> Result<CpuTensor, GpuError> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn to_host(&self, t: &CpuTensor) -> Vec<f32> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn shape<'t>(&self, t: &'t CpuTensor) -> &'t [usize] {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn add(&self, a: &CpuTensor, b: &CpuTensor) -> Result<CpuTensor, GpuError> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn scale(&self, x: &CpuTensor, alpha: f32) -> Result<CpuTensor, GpuError> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn relu(&self, x: &CpuTensor) -> Result<CpuTensor, GpuError> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn matmul(&self, a: &CpuTensor, b: &CpuTensor) -> Result<CpuTensor, GpuError> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }

    fn sum(&self, x: &CpuTensor) -> Result<f32, GpuError> {
        // TODO: plain Rust over `CpuTensor::data`.
        todo!()
    }
}

/// Implement every method by calling the GPU functions of the earlier milestones with
/// `self.gpu`.
impl Backend for Cuda {
    type Tensor = GpuTensor;

    fn name(&self) -> &'static str {
        // TODO: return "cuda".
        todo!()
    }

    fn tensor(&self, data: &[f32], shape: &[usize]) -> Result<GpuTensor, GpuError> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn to_host(&self, t: &GpuTensor) -> Vec<f32> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn shape<'t>(&self, t: &'t GpuTensor) -> &'t [usize] {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn add(&self, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn scale(&self, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn relu(&self, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn matmul(&self, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }

    fn sum(&self, x: &GpuTensor) -> Result<f32, GpuError> {
        // TODO: call this crate's GPU function with `self.gpu`.
        todo!()
    }
}
