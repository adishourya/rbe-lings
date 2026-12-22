//! Picks which GPU to use. (Given: nothing to do here.)
//!
//! wgpu calls each driver it can talk to an *adapter*. One computer often has several: a
//! graphics card, the GPU built into the processor, and a software driver that runs shaders on the
//! CPU. This takes the fastest kind there is, so a computer with no GPU at all still works as long
//! as a software driver is installed.
//!
//! To choose yourself, set `WGPU_ADAPTER_NAME` to part of a name, e.g. `WGPU_ADAPTER_NAME=llvmpipe`.

use crate::GpuError;
use wgpu::{Adapter, Backend, Backends, DeviceType, DownlevelFlags, Instance, InstanceDescriptor};

/// The best adapter that can run compute shaders.
pub(crate) fn find() -> Result<Adapter, GpuError> {
    crate::vulkan_lib::preload();
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let mut adapters = pollster::block_on(instance.enumerate_adapters(Backends::all()));
    adapters.retain(|a| {
        let flags = a.get_downlevel_capabilities().flags;
        flags.contains(DownlevelFlags::COMPUTE_SHADERS)
    });
    if let Ok(wanted) = std::env::var("WGPU_ADAPTER_NAME") {
        let wanted = wanted.to_lowercase();
        let names: Vec<String> = adapters.iter().map(|a| a.get_info().name).collect();
        adapters.retain(|a| a.get_info().name.to_lowercase().contains(&wanted));
        if adapters.is_empty() {
            return Err(GpuError::Unavailable(format!(
                "nothing matches WGPU_ADAPTER_NAME={wanted}; found {names:?}"
            )));
        }
    }
    adapters
        .into_iter()
        .min_by_key(|a| {
            let info = a.get_info();
            let kind = match info.device_type {
                DeviceType::DiscreteGpu => 0,
                DeviceType::IntegratedGpu => 1,
                DeviceType::VirtualGpu => 2,
                DeviceType::Other => 3,
                DeviceType::Cpu => 4,
            };
            // The same GPU can also show up through OpenGL, which is more limited.
            (kind, info.backend == Backend::Gl)
        })
        .ok_or_else(|| GpuError::Unavailable("no driver that can run compute shaders".into()))
}
