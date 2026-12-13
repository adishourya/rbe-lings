//! The GPU handle: a CUDA context, a stream to queue work on, and a cache of compiled kernels.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cudarc::driver::{CudaContext, CudaFunction, CudaModule, CudaStream};
use cudarc::nvrtc::{CompileOptions, compile_ptx_with_opts};

use crate::GpuError;

/// Checks that the CUDA driver library (`libcuda.so`), NVRTC (`libnvrtc.so`) and at least one
/// CUDA device can be found, and says which one is missing if not. (Given.)
///
/// cudarc loads both libraries lazily on the first call and *panics* if it can't find them, so
/// this checks first and turns a missing library into a [`GpuError::Unavailable`].
pub fn check_cuda() -> Result<(), GpuError> {
    // Finds the libraries in the usual places if they aren't on the library path (see cuda_libs.rs).
    crate::cuda_libs::preload();
    // SAFETY: both functions only try to `dlopen` the library and close it again.
    if !unsafe { cudarc::driver::sys::is_culib_present() } {
        return Err(GpuError::Unavailable(
            "the CUDA driver library (libcuda.so) was not found".into(),
        ));
    }
    if !unsafe { cudarc::nvrtc::sys::is_culib_present() } {
        return Err(GpuError::Unavailable(
            "the NVRTC runtime compiler (libnvrtc.so) was not found".into(),
        ));
    }
    match CudaContext::device_count() {
        Ok(n) if n > 0 => Ok(()),
        Ok(_) => Err(GpuError::Unavailable("no CUDA device was found".into())),
        Err(e) => Err(GpuError::Unavailable(format!(
            "the CUDA driver could not be initialised ({e:?})"
        ))),
    }
}

/// A handle to GPU 0: its context, the stream all our work is queued on, and the kernels compiled
/// so far.
pub struct Gpu {
    ctx: Arc<CudaContext>,
    stream: Arc<CudaStream>,
    /// Compiled modules, keyed by the address of their (static) source text.
    modules: Mutex<HashMap<usize, Arc<CudaModule>>>,
}

impl Gpu {
    /// Opens device 0.
    ///
    /// Call [`check_cuda`] first, so a missing library becomes an error instead of a panic, then
    /// create the context with [`CudaContext::new`] and take its default stream
    /// ([`CudaContext::default_stream`]). The kernel cache starts empty.
    pub fn new() -> Result<Gpu, GpuError> {
        // TODO: check that CUDA is there, open device 0 and take its default stream.
        todo!()
    }

    /// The device's name, e.g. `"NVIDIA GeForce RTX 4070 Laptop GPU"`.
    pub fn name(&self) -> Result<String, GpuError> {
        // TODO: ask the context for the device name.
        todo!()
    }

    /// The compute capability as `(major, minor)`, e.g. `(8, 9)` for an RTX 40-series card.
    pub fn compute_capability(&self) -> Result<(u32, u32), GpuError> {
        // TODO: ask the context, and convert the two i32s to u32.
        todo!()
    }

    /// The CUDA context. (Given.)
    pub fn context(&self) -> &Arc<CudaContext> {
        &self.ctx
    }

    /// The stream every copy and launch of this crate is queued on. (Given.)
    pub fn stream(&self) -> &Arc<CudaStream> {
        &self.stream
    }

    /// Blocks until everything queued on the stream has finished. (Given.)
    pub fn synchronize(&self) -> Result<(), GpuError> {
        Ok(self.stream.synchronize()?)
    }

    /// Compiles CUDA C source with NVRTC and loads the result into this context.
    ///
    /// Compile for this GPU's architecture: pass the option
    /// `--gpu-architecture=compute_XY` (from [`Gpu::compute_capability`]) in
    /// [`CompileOptions::options`] to [`compile_ptx_with_opts`], then load the PTX with
    /// [`CudaContext::load_module`]. Both errors convert into [`GpuError`] with `?`.
    pub fn compile(&self, src: &str) -> Result<Arc<CudaModule>, GpuError> {
        // TODO: compile `src` for compute_XY with NVRTC and load the PTX into the context.
        todo!()
    }

    /// The kernel `name` from the source `src`, compiling `src` with [`Gpu::compile`] the first
    /// time it is used and reusing the module after that. (Given.)
    pub fn function(&self, src: &'static str, name: &str) -> Result<CudaFunction, GpuError> {
        let key = src.as_ptr() as usize;
        let mut modules = self.modules.lock().unwrap_or_else(|e| e.into_inner());
        let module = match modules.get(&key) {
            Some(m) => m.clone(),
            None => {
                let m = self.compile(src)?;
                modules.insert(key, m.clone());
                m
            }
        };
        Ok(module.load_function(name)?)
    }
}
