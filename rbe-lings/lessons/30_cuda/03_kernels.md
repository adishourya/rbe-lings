# Writing and launching kernels

A kernel is a C function marked `__global__`. This milestone writes three of the simplest
possible ones (elementwise add, scale and ReLU), and the Rust side that compiles, loads and
launches them. Every later kernel is launched the same way.

## The CUDA C side

```c
extern "C" __global__ void scale(const float* x, float alpha, float* out, unsigned int n) {
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) {
        out[i] = alpha * x[i];
    }
}
```

- `__global__` means "runs on the device, launched from the host". It returns `void`; results go
  through pointers.
- `extern "C"` turns off C++ name mangling, so the kernel is found by its plain name `"scale"`.
  Forget it and loading the function fails with `CUDA_ERROR_NOT_FOUND`.
- Pointer arguments are *device* pointers. Scalars (`alpha`, `n`) are copied in by value.
- CUDA C has the usual C maths: `fmaxf`, `expf`, `sqrtf`, ... (the `f` suffix is the `float`
  version; without it you may silently compute in `double`).

## Compiling with NVRTC

```rust,ignore
use cudarc::nvrtc::{CompileOptions, compile_ptx_with_opts};

const SRC: &str = include_str!("../kernels/elementwise.cu");

let opts = CompileOptions {
    options: vec!["--gpu-architecture=compute_89".into()],
    ..Default::default()
};
let ptx = compile_ptx_with_opts(SRC, opts)?;   // CUDA C -> PTX
let module = ctx.load_module(ptx)?;           // PTX -> machine code, loaded in the context
let scale = module.load_function("scale")?;   // CudaFunction
```

`compute_89` asks for PTX for the virtual architecture of compute capability 8.9; build it from
`compute_capability()` rather than hard-coding it. A syntax error in the `.cu` file comes back as
a `CompileError` holding NVRTC's log, which `GpuError` turns into readable compiler output.

Compiling takes tens of milliseconds, far too slow to repeat on every call. `Gpu::function(src,
name)` (given) caches modules by source text, so each `.cu` file is compiled once per `Gpu`;
you write `Gpu::compile`, which it calls.

## Choosing a launch configuration

```rust,ignore
let cfg = LaunchConfig {
    grid_dim: (n.div_ceil(256), 1, 1),  // blocks
    block_dim: (256, 1, 1),             // threads per block
    shared_mem_bytes: 0,
};
```

Block size: a multiple of 32 (a warp), at most 1024. 128 to 512 is the usual sweet spot: enough
warps per block to hide latency, small enough that several blocks fit on each SM. 256 is a fine
default. The grid is then the number of blocks needed to cover `n`, rounded *up* with
`div_ceil`. Rounding down would skip the tail; rounding up leaves up to 255 idle threads, which
the `if (i < n)` keeps from writing past the buffer.

A grid of zero blocks is an error (`CUDA_ERROR_INVALID_VALUE`), so for empty tensors return the
empty result without launching.

## Launching: an `unsafe` contract

```rust,ignore
use cudarc::driver::PushKernelArg;

let mut out = stream.alloc_zeros::<f32>(n as usize)?;
let mut launch = stream.launch_builder(&scale);
launch.arg(&x).arg(&alpha).arg(&mut out).arg(&n);  // in the kernel's parameter order
unsafe { launch.launch(cfg) }?;
```

Why `unsafe`? Because nothing checks the arguments against the kernel. The PTX doesn't carry
Rust types; the driver just copies the bytes you push into the parameter slots. Push a `usize`
where the kernel wants an `unsigned int`, or forget an argument, and the kernel reads garbage and
may write anywhere in device memory. The contract you uphold in the `SAFETY:` comment:

- the arguments match the kernel's parameters in number, order and type (`&CudaSlice<f32>` for
  `const float*`, `&mut CudaSlice<f32>` for `float*`, `&u32` for `unsigned int`, `&f32` for
  `float`);
- the buffers are long enough for every index the kernel touches, given `n` and its bounds check.

What cudarc *does* check is the Rust side: the builder borrows each buffer, so you can't drop or
move one while it's being pushed, and the stream records the launch so later copies of `out`
wait for it.

Launching returns as soon as the work is queued. A kernel that crashes (an illegal address, say)
reports the error at a later call, often the next copy back to the host.

## Your task

`Gpu::compile` in `device.rs`; in `gpu/kernels/elementwise.cu` the three kernel bodies; in
`ops.rs` `launch_1d`, `add`, `scale` and `relu`. `add` needs equal shapes; the output always
takes the input's shape. A test launches your kernels directly with more threads than elements,
on longer buffers, and checks nothing past `n` changed.

## Traps

- **Missing bounds check.** Writing past the end of a buffer on the GPU usually doesn't crash; it
  corrupts a neighbouring allocation. The test catches it, but in real code you wouldn't notice.
- **Argument type mismatch.** `n` as `usize` (8 bytes) for an `unsigned int` (4 bytes) shifts the
  meaning of every parameter after it. Convert first: `let n = len as u32;`.
- **`float` vs `double`.** `max(x, 0.0)` in CUDA C is `double`; use `fmaxf(x, 0.0f)`.

## See also

- [CUDA C++ Programming Guide: kernels](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#kernels)
- [`LaunchArgs`](https://docs.rs/cudarc/latest/cudarc/driver/safe/struct.LaunchArgs.html),
  [`LaunchConfig`](https://docs.rs/cudarc/latest/cudarc/driver/safe/struct.LaunchConfig.html)
- [NVRTC options](https://docs.nvidia.com/cuda/nvrtc/index.html#supported-compile-options)
- The Rustonomicon: [Working with unsafe](https://doc.rust-lang.org/nomicon/working-with-unsafe.html)
