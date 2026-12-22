//! The GPU handle: a device, the queue its work goes through, and the kernels compiled so far.

use std::collections::HashMap;
use std::sync::Mutex;

use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferUsages,
    CommandEncoderDescriptor, ComputePassDescriptor, ComputePipeline, ComputePipelineDescriptor,
    Device, DeviceDescriptor, DeviceType, ErrorFilter, PipelineLayoutDescriptor, Queue,
    ShaderModuleDescriptor, ShaderSource, ShaderStages,
};

use crate::{GpuError, adapter};

/// An open GPU.
pub struct Gpu {
    info: wgpu::AdapterInfo,
    device: Device,
    queue: Queue,
    /// Compiled kernels, by the address of their (static) source and their name.
    kernels: Mutex<HashMap<(usize, &'static str), ComputePipeline>>,
}

impl Gpu {
    /// Opens the best GPU of this computer.
    ///
    /// [`adapter::find`] picks the adapter. Ask it for a device and a queue with
    /// `adapter.request_device(..)`, passing `required_limits: adapter.limits()` (otherwise you get
    /// the small limits every WebGPU browser guarantees) and defaults for the rest. The call is
    /// async: wait for it with [`pollster::block_on`], and turn its error into
    /// [`GpuError::Unavailable`]. The kernel cache starts empty.
    pub fn new() -> Result<Gpu, GpuError> {
        let adapter = adapter::find()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|e| GpuError::Unavailable(e.to_string()))?;
        Ok(Gpu {
            info: adapter.get_info(),
            device,
            queue,
            kernels: Mutex::new(HashMap::new()),
        })
    }

    /// The GPU's name and the system it's reached through, e.g. `"Apple M2 (Metal)"`. (Given.)
    pub fn name(&self) -> String {
        format!("{} ({:?})", self.info.name, self.info.backend)
    }

    /// Whether this is a software driver, running kernels on the CPU. (Given.)
    pub fn is_software(&self) -> bool {
        self.info.device_type == DeviceType::Cpu
    }

    /// The device: creates buffers and kernels. (Given.)
    pub fn device(&self) -> &Device {
        &self.device
    }

    /// The queue: takes copies and recorded commands, and runs them in order. (Given.)
    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    /// Blocks until all the work submitted so far has finished. (Given.)
    pub fn synchronize(&self) {
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the GPU stopped responding");
    }

    /// Runs `kernel` with `groups` workgroups in x, y and z.
    ///
    /// The kernel sees `params` as binding 0, `inputs` as bindings 1, 2, ... and `output` as the
    /// last one: [`Gpu::bind`] sets that up. To run it, record commands and submit them:
    ///
    /// 1. make a command encoder (`device.create_command_encoder`);
    /// 2. begin a compute pass on it, and on the pass set the pipeline, set bind group 0 and call
    ///    `dispatch_workgroups`;
    /// 3. drop the pass (it borrows the encoder), `finish()` the encoder, and `submit` the result
    ///    to the queue.
    ///
    /// This returns before the GPU is done: only [`Gpu::synchronize`] and
    /// [`GpuTensor::to_host`](crate::GpuTensor::to_host) wait.
    pub fn dispatch(
        &self,
        kernel: &ComputePipeline,
        params: [u32; 4],
        inputs: &[&Buffer],
        output: &Buffer,
        groups: [u32; 3],
    ) {
        let bind_group = self.bind(kernel, params, inputs, output);
        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor::default());
            pass.set_pipeline(kernel);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(groups[0], groups[1], groups[2]);
        }
        self.queue.submit([encoder.finish()]);
    }

    /// `Ok` if the GPU accepts this many workgroups in one dispatch, else
    /// [`GpuError::TooLarge`]. (Given.)
    pub fn check_groups(&self, groups: [u32; 3]) -> Result<(), GpuError> {
        let max = self.device.limits().max_compute_workgroups_per_dimension;
        if groups.iter().any(|&g| g > max) {
            return Err(GpuError::TooLarge(format!(
                "{groups:?} workgroups, but at most {max} are allowed in each direction"
            )));
        }
        Ok(())
    }

    /// Connects buffers to a kernel's `@binding` numbers. (Given.)
    fn bind(
        &self,
        kernel: &ComputePipeline,
        params: [u32; 4],
        inputs: &[&Buffer],
        output: &Buffer,
    ) -> BindGroup {
        let params = self.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("params"),
            contents: bytemuck::cast_slice(&params),
            usage: BufferUsages::UNIFORM,
        });
        let entries: Vec<BindGroupEntry> = std::iter::once(&params)
            .chain(inputs.iter().copied())
            .chain([output])
            .zip(0..)
            .map(|(buffer, binding)| BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        self.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &kernel.get_bind_group_layout(0),
            entries: &entries,
        })
    }

    /// The kernel `name` from the WGSL source `src`, compiled the first time it's asked for and
    /// reused after that. It takes one uniform buffer, `inputs` read-only storage buffers and one
    /// read-write one, in that order. (Given.)
    pub fn kernel(
        &self,
        src: &'static str,
        name: &'static str,
        inputs: u32,
    ) -> Result<ComputePipeline, GpuError> {
        let mut kernels = self.kernels.lock().unwrap_or_else(|e| e.into_inner());
        let key = (src.as_ptr() as usize, name);
        if let Some(kernel) = kernels.get(&key) {
            return Ok(kernel.clone());
        }
        // Without an error scope, wgpu panics on a shader that doesn't compile.
        let scope = self.device.push_error_scope(ErrorFilter::Validation);
        let kernel = self.compile(src, name, inputs);
        if let Some(e) = pollster::block_on(scope.pop()) {
            return Err(GpuError::Shader(e.to_string()));
        }
        kernels.insert(key, kernel.clone());
        Ok(kernel)
    }

    fn compile(&self, src: &str, name: &str, inputs: u32) -> ComputePipeline {
        let module = self.device.create_shader_module(ShaderModuleDescriptor {
            label: Some(name),
            source: ShaderSource::Wgsl(src.into()),
        });
        let entries: Vec<BindGroupLayoutEntry> = (0..inputs + 2)
            .map(|binding| BindGroupLayoutEntry {
                binding,
                visibility: ShaderStages::COMPUTE,
                ty: BindingType::Buffer {
                    ty: match binding {
                        0 => BufferBindingType::Uniform,
                        b => BufferBindingType::Storage {
                            read_only: b <= inputs,
                        },
                    },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            })
            .collect();
        let group = self
            .device
            .create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries: &entries,
            });
        let layout = self
            .device
            .create_pipeline_layout(&PipelineLayoutDescriptor {
                bind_group_layouts: &[Some(&group)],
                ..Default::default()
            });
        self.device
            .create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(name),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(name),
                compilation_options: Default::default(),
                cache: None,
            })
    }
}
