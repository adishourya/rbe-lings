# Contexts, streams and device memory

Before a kernel can run, three things have to exist: a *context* on the device, a *stream* to
queue work on, and buffers in device memory. `cudarc` wraps each in a Rust type with ownership
semantics, so most of the usual CUDA bookkeeping (freeing memory, releasing the context) is done
by `Drop`.

## Context and stream

```rust,ignore
use cudarc::driver::CudaContext;

let ctx = CudaContext::new(0)?;          // Arc<CudaContext> on device 0
println!("{}", ctx.name()?);             // "NVIDIA GeForce RTX 4070 Laptop GPU"
println!("{:?}", ctx.compute_capability()?); // (8, 9)
let stream = ctx.default_stream();       // Arc<CudaStream>
```

- A **context** is the GPU's equivalent of a process: it owns the device memory and the loaded
  kernels. `CudaContext::new(0)` retains device 0's *primary* context, the one shared by everything
  in this process. Two `CudaContext::new(0)` calls give two handles to the same context, so memory
  made through one is usable through the other.
- A **stream** is an in-order queue of work (copies and kernel launches). Work on one stream runs
  in order; work on different streams may overlap. The *default* stream is enough for us.
- The **compute capability** `(major, minor)` names the GPU's architecture generation: 8.9 is Ada
  Lovelace. It decides which instructions the compiled code may use; you'll pass it to NVRTC in
  the next milestone.

Both are `Arc`s because many objects hold on to them: every buffer remembers its stream, every
kernel its module and context.

## Device memory: `CudaSlice<T>`

```rust,ignore
let host = vec![1.0f32, 2.0, 3.0];
let dev = stream.clone_htod(&host)?;              // CudaSlice<f32>: host to device
let zeros = stream.alloc_zeros::<f32>(1 << 20)?;  // allocated and zeroed on the device
let back: Vec<f32> = stream.clone_dtoh(&dev)?;    // device to host
assert_eq!(back, host);
// `dev` and `zeros` are freed when dropped.
```

A `CudaSlice<T>` is like a `Box<[T]>` that lives in GPU memory: it owns the allocation, knows
its length, and frees the memory in `Drop`. You can't index it or take a `&[T]` of it, because the
CPU can't dereference a device pointer. All you can do is copy it and hand it to kernels.

`htod`/`dtoh` mean host-to-device and device-to-host. `T` must implement cudarc's `DeviceRepr`
(plain data: integers, floats, `#[repr(C)]` structs of them). `alloc_zeros` sets the memory on
the device itself, with no host buffer and no copy; prefer it to copying a `vec![0.0; n]` over.

Copies are queued on the stream like everything else. `clone_dtoh` into a `Vec` waits for the
stream to finish first, so the values you get back include every kernel queued before it.

## A tensor on the device

A tensor is a buffer plus a shape. The shape is small and read by the host all the time, so it
stays on the host; only the data moves:

```rust,ignore
pub struct GpuTensor {
    data: CudaSlice<f32>,  // numel(shape) floats, row-major
    shape: Vec<usize>,
}
```

The number of elements is the product of the shape, with two edge cases to keep straight: the
scalar shape `[]` has *one* element (the empty product), and any shape with a 0 in it has none.
Empty tensors are legal and useful (an empty batch), and allocating 0 bytes works fine.

Because the shape is just metadata, `reshape` costs nothing: it keeps the same `CudaSlice`
and swaps the `Vec<usize>`, after checking that the element count matches. Taking `self` by value
makes that cheap and safe: the old tensor is moved into the new one, so no two tensors alias one
buffer.

## Errors, and a missing GPU

Driver calls return `Result<_, DriverError>`, a wrapper around a `CUresult` code. This crate
collects everything into `GpuError`, with `From` impls so `?` works on both driver and NVRTC
errors.

One trap: with `dynamic-loading`, cudarc opens `libcuda.so` on the first call and *panics* if it
can't find it. `check_cuda()` (given) tries to open both libraries first and returns a
`GpuError::Unavailable` saying which is missing; `Gpu::new` should call it before touching the
driver.

## Your task

In `gpu/src/device.rs`: `Gpu::new`, `name` and `compute_capability`. In `gpu/src/tensor.rs`:
`from_host` (checking the length against the shape), `zeros`, `to_host` and `reshape`. A
`CudaSlice` knows its stream (`slice.stream()`), which is all `to_host` needs. Leave
`Gpu::compile` for the next milestone.

## Traps

- **Length vs shape.** `from_host(&[1.0, 2.0], &[])` is an error: a scalar holds exactly one value.
- **Copies aren't free.** Uploading a million floats takes far longer than adding them. Don't
  copy back and forth between operations.
- **Device pointers aren't host pointers.** Nothing in `CudaSlice` hands out a `&[T]`, by design.

## See also

- [`CudaContext`](https://docs.rs/cudarc/latest/cudarc/driver/safe/struct.CudaContext.html),
  [`CudaStream`](https://docs.rs/cudarc/latest/cudarc/driver/safe/struct.CudaStream.html),
  [`CudaSlice`](https://docs.rs/cudarc/latest/cudarc/driver/safe/struct.CudaSlice.html)
- [CUDA driver API: context management](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__CTX.html)
- [CUDA C++ Programming Guide: compute capabilities](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#compute-capabilities)
- The Book: [`Drop`](https://doc.rust-lang.org/book/ch15-03-drop.html)
