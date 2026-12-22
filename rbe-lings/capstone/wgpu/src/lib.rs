//! rbe-wgpu: GPU kernels that run on any GPU.
//!
//! Kernels are written in WGSL (`shaders/*.wgsl`) and run through [`wgpu`], which talks to Vulkan,
//! Metal or Direct3D 12, whichever the computer has. Milestones:
//!
//! 1. `device.rs` (`Gpu::new`), `tensor.rs`: open the GPU, and tensors that live in its memory.
//! 2. `shaders/binary.wgsl`, `shaders/unary.wgsl`, `device.rs` (`Gpu::dispatch`), `ops.rs`:
//!    elementwise `add`, `scale`, `relu`.
//! 3. `shaders/reduce.wgsl`, `reduce.rs`: a tree reduction in workgroup memory (`sum`).
//! 4. `shaders/matmul.wgsl`, `matmul.rs`: matrix multiplication, naive and tiled.
//! 5. `interop.rs`: your `rbe_tensor::Tensor`s on your GPU.
//!
//! What you need, and what to do if no GPU is found: see `README.md` next to this `Cargo.toml`.

mod adapter;
pub mod device;
mod error;
pub mod interop;
pub mod matmul;
pub mod ops;
pub mod reduce;
pub mod tensor;
mod vulkan_lib;

pub use device::Gpu;
pub use error::GpuError;
pub use tensor::GpuTensor;
