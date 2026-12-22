# Your first kernels

A kernel has two halves: a WGSL file that says what one invocation does, and Rust that connects the
buffers and starts it.

## WGSL in five minutes

WGSL was designed after Rust, and it shows: `fn`, `let`, `->`, `u32`, `f32`.

```wgsl
struct Params {
    n: u32,
    alpha: f32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> x: array<f32>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(256)
fn scale(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i < params.n {
        out[i] = params.alpha * x[i];
    }
}
```

Two differences to watch for: `let` can never change (there's no `let mut`), and `var` is the kind
that can. Numbers don't convert by themselves: write `f32(i)`, not `i as f32`.

The `@binding` lines are the kernel's parameters:

- `var<uniform>`: a few small values, the same for every invocation.
- `var<storage, read>`: a big array, only for reading.
- `var<storage, read_write>`: a big array you may write to.

`@builtin(global_invocation_id)` asks for this invocation's number. It has x, y and z parts; for a
list you use only x.

## Running it from Rust

You record what should happen, then submit the recording:

```rust,ignore
let mut encoder = device.create_command_encoder(&Default::default());
{
    let mut pass = encoder.begin_compute_pass(&Default::default());
    pass.set_pipeline(&kernel);                    // which kernel
    pass.set_bind_group(0, &bind_group, &[]);      // which buffers
    pass.dispatch_workgroups(groups, 1, 1);        // how many workgroups in x, y, z
}                                                  // the pass ends here
queue.submit([encoder.finish()]);
```

The inner `{ }` is the borrow checker at work. `pass` borrows `encoder` mutably; `finish` needs the
encoder back; dropping `pass` at the brace returns it. In a C graphics API you must remember to call
the "end pass" function yourself.

`dispatch_workgroups` counts *workgroups*, not elements. For 1000 elements and 256 per workgroup,
that's `1000u32.div_ceil(256)`, so 4.

## Sending a float as a u32

`dispatch` takes its params as four `u32`s. To send `alpha`, use `alpha.to_bits()`: the same 32
bits, called an integer. The WGSL struct declares that field as `f32`, so the kernel reads them as a
float again.

```rust
fn main() {
    let alpha = 1.5f32;
    println!("{:#x}", alpha.to_bits()); // 0x3fc00000: the bits
    println!("{}", alpha as u32); // 1: a conversion, which is not what we want here
}
```

In C you'd reach for a `union`, or for `*(uint32_t *)&alpha`, which breaks the aliasing rules and is
undefined behaviour. `to_bits` is the safe, named way.

## No unsafe

Kernels get shapes and sizes from the CPU, and one wrong index could read somebody else's memory. In
CUDA, that's your problem, and launching a kernel from Rust is `unsafe`. WebGPU was made for web
pages, which nobody trusts, so it checks: an index out of range can't touch memory outside your
buffer. You may still get a wrong *answer*, which is why the bounds check in your kernel matters.

## Your task

Four files: the kernel `add` in `shaders/binary.wgsl`, `scale` and `relu` in `shaders/unary.wgsl`,
`Gpu::dispatch` in `src/device.rs`, and the functions in `src/ops.rs`. (`o` cycles through them.)

## Traps

- **A kernel that compiles and does nothing.** If you get all zeros, the kernel body is probably
  still empty, or you dispatched 0 workgroups.
- **`GpuError::Shader`** contains the WGSL compiler's message, with line and column.
- **Mismatched numbers.** `@workgroup_size(256)` in WGSL and `GROUP` in Rust must agree. The
  compiler can't see both.

## See also

- [Tour of WGSL](https://google.github.io/tour-of-wgsl/), an interactive introduction
- [`wgpu::ComputePass`](https://docs.rs/wgpu/latest/wgpu/struct.ComputePass.html)
