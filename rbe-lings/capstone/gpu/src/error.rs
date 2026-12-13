//! The crate's error type. (Given: nothing to do here.)

use std::fmt;

use cudarc::driver::DriverError;
use cudarc::nvrtc::CompileError;

/// Everything that can go wrong in rbe-gpu.
#[derive(Debug)]
pub enum GpuError {
    /// No usable CUDA setup: the driver library, NVRTC or a device is missing.
    Unavailable(String),
    /// A CUDA driver call failed (allocation, copy, launch, ...).
    Driver(DriverError),
    /// NVRTC rejected a kernel source; the string is the compiler log.
    Compile(String),
    /// Shapes that don't fit together, or data that doesn't match its shape.
    Shape(String),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GpuError::Unavailable(why) => write!(
                f,
                "CUDA is not available: {why}\n\
                 See rbe-lings/capstone/gpu/README.md for how to set up the CUDA driver and NVRTC \
                 (it's looked for on the library path, in $CUDA_PATH, in capstone/.cuda*/lib, in \
                 /run/opengl-driver/lib, /usr/local/cuda/lib64 and the nix store)."
            ),
            GpuError::Driver(e) => write!(f, "CUDA driver error: {e:?}"),
            GpuError::Compile(log) => write!(f, "NVRTC could not compile the kernel:\n{log}"),
            GpuError::Shape(msg) => write!(f, "shape error: {msg}"),
        }
    }
}

impl std::error::Error for GpuError {}

impl From<DriverError> for GpuError {
    fn from(e: DriverError) -> Self {
        GpuError::Driver(e)
    }
}

impl From<CompileError> for GpuError {
    fn from(e: CompileError) -> Self {
        match e {
            CompileError::CompileError { log, .. } => {
                GpuError::Compile(log.to_string_lossy().into_owned())
            }
            other => GpuError::Compile(format!("{other:?}")),
        }
    }
}
