# rbe-wgpu: GPU kernels on any GPU

Part 5 of the capstone. You write kernels in WGSL (`shaders/*.wgsl`) and the Rust code that runs them
through [wgpu](https://docs.rs/wgpu). They run on NVIDIA, AMD, Intel, Apple and other GPUs, and on
the CPU if there's no GPU.

| Milestone | Test | You edit |
|---|---|---|
| wgpu_m1: open the GPU, `GpuTensor` | `m1_buffers` | `src/device.rs` (`Gpu::new`), `src/tensor.rs` |
| wgpu_m2: add, scale, relu | `m2_elementwise` | `shaders/binary.wgsl`, `shaders/unary.wgsl`, `src/device.rs` (`dispatch`), `src/ops.rs` |
| wgpu_m3: tree reduction | `m3_reduce` | `shaders/reduce.wgsl`, `src/reduce.rs` |
| wgpu_m4: matmul, naive and tiled | `m4_matmul` | `shaders/matmul.wgsl`, `src/matmul.rs` |
| wgpu_m5: `rbe-tensor` tensors on the GPU | `m5_interop` | `src/interop.rs` |

Run a milestone from `capstone/` (the tutor does the same when you submit):

```sh
cargo test -p rbe-wgpu --test m1_buffers -- --nocapture   # prints which GPU is used
cargo test -p rbe-wgpu --test m4_matmul -- --nocapture    # prints timings
```

## What you need

**macOS** and **Windows 10 or later**: nothing. Metal and Direct3D 12 are part of the system.

**Linux**: a Vulkan driver, which most desktop installs already have. If the tests say there's no
usable GPU, install the loader and Mesa's drivers, which cover AMD, Intel and the software driver:

| Distribution | Packages |
|---|---|
| Debian, Ubuntu | `libvulkan1 mesa-vulkan-drivers` |
| Fedora | `vulkan-loader mesa-vulkan-drivers` |
| Arch | `vulkan-icd-loader`, plus `vulkan-radeon`, `vulkan-intel` or `vulkan-swrast` (software) |

For NVIDIA, Vulkan comes with NVIDIA's own driver.

**NixOS**: the drivers come with `hardware.graphics.enable`. The loader isn't on the library path, so
`src/vulkan_lib.rs` looks for it in `/nix/store`. If it isn't there, run this in `capstone/`:

```sh
nix build 'nixpkgs#vulkan-loader' -o .vulkan-loader
```

## No GPU, or a virtual machine

Mesa's software driver, *llvmpipe* (also called lavapipe), runs the kernels on the CPU. It's in the
Linux packages above. Windows has its own, the Microsoft Basic Render Driver. They are chosen
automatically if there's no real GPU. Every milestone can be passed on one.

## Choosing a GPU

By default the crate prefers a graphics card, then a built-in GPU, then a software driver. To choose
yourself, give part of the name:

```sh
WGPU_ADAPTER_NAME=intel cargo test -p rbe-wgpu --test m1_buffers -- --nocapture
WGPU_ADAPTER_NAME=llvmpipe cargo test -p rbe-wgpu
```

The second line is also a good check of your kernels: a missing barrier may go unnoticed on one
driver and fail on another.

Reference solutions are in `capstone/solutions/wgpu/`.
