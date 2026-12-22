# Your tensors on your GPU

You have a tensor library that runs on the CPU, built on your own allocator, and a set of GPU
kernels. The last step joins them: take a `Tensor<f32>`, multiply it on the GPU, get a `Tensor<f32>`
back.

## Views don't travel as they are

In your tensor library, `t()` and `narrow` copy nothing. They return a new shape and new strides
over the *same* buffer:

```text
t        shape [2, 3], buffer 0 1 2 3 4 5     rows: [0 1 2] [3 4 5]
t.t()    shape [3, 2], the same buffer        rows: [0 3] [1 4] [2 5]
```

Your kernels know nothing about strides. They expect the elements in row-major order. Upload the
buffer of `t.t()` as it is, and the kernel sees `[0 1] [2 3] [4 5]`: a wrong answer with no error at
all.

So upload the elements in *logical* order. When the tensor happens to be stored that way,
`as_slice()` returns `Some` and nothing needs rearranging. Otherwise `to_vec()` gathers them.

`as_slice` returning an `Option` is Rust's design at work. A C library would have a comment: "only
valid if contiguous". Here you can't get at the slice without handling the other case.

## When is the GPU worth it?

Copying costs time too. To multiply two small matrices, the CPU is finished before the data has even
reached the graphics card. As a rough guide:

- **A lot of arithmetic per element copied**: matrix multiplication does `n³` work on `n²` data, so
  from some size on, the GPU wins clearly.
- **Little arithmetic per element**: adding two tensors that live on the CPU is nearly always faster
  on the CPU.
- **Several steps in a row**: copy once, do them all on the GPU, copy the result back once.

That's why `ops::add` and the others take and return `GpuTensor`s, not `Vec`s.

## Your task

`wgpu/src/interop.rs`: `from_tensor`, `to_tensor` and `matmul_on_gpu`. They're short.

## Where to go from here

You've now written an allocator, a tensor library, automatic differentiation, multi-threaded CPU
code and GPU kernels that run on any brand of hardware.

- **With an NVIDIA card**, the optional last chapter does the same in CUDA, where the lower-level
  controls are.
- **Without one**, look at [burn](https://burn.dev), a deep-learning framework in Rust that can run
  on wgpu. Much of its inside will look familiar.
- wgpu also runs in the browser: the same kernels, on a web page.

## See also

- [`wgpu` examples](https://github.com/gfx-rs/wgpu/tree/trunk/examples)
- [CubeCL](https://github.com/tracel-ai/cubecl), which lets you write GPU kernels in Rust itself
