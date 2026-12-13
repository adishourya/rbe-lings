//! The GPU handle: a CUDA context, a stream to queue work on, and a cache of compiled kernels.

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
        check_cuda()?;
        // The *primary* context of device 0: every `Gpu` in this process shares it, so tensors
        // made through one handle can be used with another.
        let ctx = CudaContext::new(0)?;
        let stream = ctx.default_stream();
        Ok(Gpu {
            ctx,
            stream,
            modules: Mutex::default(),
        })
    }

    /// The device's name, e.g. `"NVIDIA GeForce RTX 4070 Laptop GPU"`.
    pub fn name(&self) -> Result<String, GpuError> {
        Ok(self.ctx.name()?)
    }

    /// The compute capability as `(major, minor)`, e.g. `(8, 9)` for an RTX 40-series card.
    pub fn compute_capability(&self) -> Result<(u32, u32), GpuError> {
        let (major, minor) = self.ctx.compute_capability()?;
        // The driver hands back C ints; they are never negative.
        Ok((major as u32, minor as u32))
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
        let (major, minor) = self.compute_capability()?;
        // `compute_XY` produces PTX for a *virtual* architecture; the driver finishes the job
        // (PTX to machine code for this exact chip) when the module is loaded.
        let opts = CompileOptions {
            options: vec![format!("--gpu-architecture=compute_{major}{minor}")],
            ..Default::default()
        };
        let ptx = compile_ptx_with_opts(src, opts)?;
        Ok(self.ctx.load_module(ptx)?)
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
