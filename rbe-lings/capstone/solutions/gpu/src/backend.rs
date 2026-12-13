//! One set of operations, two places to run them: the [`Backend`] trait, implemented by [`Cpu`]
//! (plain Rust loops) and [`Cuda`] (the kernels of the earlier milestones).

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

impl Cpu {
    /// Applies `f` to every element: the shared body of the CPU's elementwise ops.
    fn map(x: &CpuTensor, f: impl Fn(f32) -> f32) -> CpuTensor {
        CpuTensor {
            data: x.data.iter().map(|&v| f(v)).collect(),
            shape: x.shape.clone(),
        }
    }
}

/// Implement every method with ordinary loops / iterators over `CpuTensor::data`, returning the
/// same errors the GPU functions return for bad shapes.
impl Backend for Cpu {
    type Tensor = CpuTensor;

    fn name(&self) -> &'static str {
        "cpu"
    }

    fn tensor(&self, data: &[f32], shape: &[usize]) -> Result<CpuTensor, GpuError> {
        if data.len() != numel(shape) {
            return Err(GpuError::Shape(format!(
                "{} values don't fill shape {shape:?}",
                data.len()
            )));
        }
        Ok(CpuTensor {
            data: data.to_vec(),
            shape: shape.to_vec(),
        })
    }

    fn to_host(&self, t: &CpuTensor) -> Vec<f32> {
        t.data.clone()
    }

    fn shape<'t>(&self, t: &'t CpuTensor) -> &'t [usize] {
        &t.shape
    }

    fn add(&self, a: &CpuTensor, b: &CpuTensor) -> Result<CpuTensor, GpuError> {
        if a.shape != b.shape {
            return Err(GpuError::Shape(format!(
                "add: shapes {:?} and {:?} differ",
                a.shape, b.shape
            )));
        }
        Ok(CpuTensor {
            data: a.data.iter().zip(&b.data).map(|(x, y)| x + y).collect(),
            shape: a.shape.clone(),
        })
    }

    fn scale(&self, x: &CpuTensor, alpha: f32) -> Result<CpuTensor, GpuError> {
        Ok(Cpu::map(x, |v| alpha * v))
    }

    fn relu(&self, x: &CpuTensor) -> Result<CpuTensor, GpuError> {
        Ok(Cpu::map(x, |v| v.max(0.0)))
    }

    fn matmul(&self, a: &CpuTensor, b: &CpuTensor) -> Result<CpuTensor, GpuError> {
        let (m, k, n) = match (a.shape.as_slice(), b.shape.as_slice()) {
            (&[m, k], &[k2, n]) if k == k2 => (m, k, n),
            (sa, sb) => {
                return Err(GpuError::Shape(format!(
                    "matmul needs (m, k) @ (k, n), got {sa:?} @ {sb:?}"
                )));
            }
        };
        let mut c = vec![0.0; m * n];
        // i-p-j order: the inner loop walks rows of b and c contiguously, which caches well.
        for i in 0..m {
            for p in 0..k {
                let aip = a.data[i * k + p];
                for j in 0..n {
                    c[i * n + j] += aip * b.data[p * n + j];
                }
            }
        }
        Ok(CpuTensor {
            data: c,
            shape: vec![m, n],
        })
    }

    fn sum(&self, x: &CpuTensor) -> Result<f32, GpuError> {
        Ok(x.data.iter().sum())
    }
}

/// Implement every method by calling the GPU functions of the earlier milestones with
/// `self.gpu`.
impl Backend for Cuda {
    type Tensor = GpuTensor;

    fn name(&self) -> &'static str {
        "cuda"
    }

    fn tensor(&self, data: &[f32], shape: &[usize]) -> Result<GpuTensor, GpuError> {
        GpuTensor::from_host(&self.gpu, data, shape)
    }

    fn to_host(&self, t: &GpuTensor) -> Vec<f32> {
        t.to_host()
    }

    fn shape<'t>(&self, t: &'t GpuTensor) -> &'t [usize] {
        t.shape()
    }

    fn add(&self, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
        ops::add(&self.gpu, a, b)
    }

    fn scale(&self, x: &GpuTensor, alpha: f32) -> Result<GpuTensor, GpuError> {
        ops::scale(&self.gpu, x, alpha)
    }

    fn relu(&self, x: &GpuTensor) -> Result<GpuTensor, GpuError> {
        ops::relu(&self.gpu, x)
    }

    fn matmul(&self, a: &GpuTensor, b: &GpuTensor) -> Result<GpuTensor, GpuError> {
        // The faster kernel; both compute the same product.
        matmul::matmul_tiled(&self.gpu, a, b)
    }

    fn sum(&self, x: &GpuTensor) -> Result<f32, GpuError> {
        reduce::sum(&self.gpu, x)
    }
}
