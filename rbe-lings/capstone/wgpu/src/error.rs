//! The crate's error type. (Given: nothing to do here.)

use std::fmt;

/// Everything that can go wrong in rbe-wgpu.
#[derive(Clone, Debug, PartialEq)]
pub enum GpuError {
    /// No usable GPU or software driver was found, or it refused to open.
    Unavailable(String),
    /// A WGSL shader didn't compile; the string is the compiler's message.
    Shader(String),
    /// Shapes that don't fit together, or data that doesn't match its shape.
    Shape(String),
    /// More data than this GPU takes in one buffer or one dispatch.
    TooLarge(String),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GpuError::Unavailable(why) => write!(
                f,
                "no usable GPU: {why}\n\
                 See rbe-lings/capstone/wgpu/README.md: on Linux you may need a Vulkan driver, and \
                 there is one that runs on the CPU if you have no GPU."
            ),
            GpuError::Shader(log) => write!(f, "the shader doesn't compile:\n{log}"),
            GpuError::Shape(msg) => write!(f, "shape error: {msg}"),
            GpuError::TooLarge(msg) => write!(f, "too large for this GPU: {msg}"),
        }
    }
}

impl std::error::Error for GpuError {}
