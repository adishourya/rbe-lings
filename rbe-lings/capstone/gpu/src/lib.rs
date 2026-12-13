//! rbe-gpu: a small CUDA backend for the capstone.
//!
//! Kernels are written in CUDA C (`kernels/*.cu`), embedded with `include_str!`, compiled at run
//! time by NVRTC and launched through the [`cudarc`] driver API. Milestones:
//!
//! 1. `device.rs`, `tensor.rs`: a [`Gpu`] handle and a [`GpuTensor`] that lives in device memory.
//! 2. `kernels/elementwise.cu`, `ops.rs`: elementwise `add`, `scale`, `relu`.
//! 3. `kernels/reduce.cu`, `reduce.rs`: a shared-memory tree reduction (`sum`).
//! 4. `kernels/matmul.cu`, `matmul.rs`: a naive matrix multiply.
//! 5. the same files: a tiled, shared-memory matrix multiply.
//! 6. `backend.rs`: one `Backend` trait, implemented on the CPU and on CUDA.
//! 7. `interop.rs`: moving `rbe_tensor::Tensor`s to the GPU and back, and a GPU matmul for them.
//!
//! Setup (CUDA driver and NVRTC): see `README.md` next to this crate's `Cargo.toml`.

pub mod backend;
mod cuda_libs;
pub mod device;
mod error;
pub mod interop;
pub mod matmul;
pub mod ops;
pub mod reduce;
pub mod tensor;

/// The CUDA bindings this crate is built on, re-exported so callers (and tests) can use the same
/// version: `rbe_gpu::cudarc::driver::LaunchConfig`, ...
pub use cudarc;

pub use device::{Gpu, check_cuda};
pub use error::GpuError;
pub use tensor::GpuTensor;
