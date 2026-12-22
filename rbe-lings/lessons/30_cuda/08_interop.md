# Bringing it together: your tensors on your GPU

You now have two libraries. `rbe-tensor` is a strided CPU tensor with zero-copy views. `rbe-gpu`
keeps dense buffers in device memory and runs the kernels you wrote. This last milestone connects
them, so a `Tensor<f32>` can go to the GPU, be multiplied there by your tiled kernel, and come
back as an ordinary tensor.

## Views must be gathered before they're uploaded

A `Tensor` is a shared buffer plus `offset`, `shape` and `strides`. After `t.t()` the buffer is
unchanged and only the strides are swapped:

```text
t      shape [2, 3]  strides [3, 1]   buffer [0, 1, 2, 3, 4, 5]
t.t()  shape [3, 2]  strides [1, 3]   same buffer
```

Your kernels index with `row * cols + col`, so they assume a **dense row-major** buffer. If you
copied the raw buffer of `t.t()` to the device, the GPU would see `[[0, 1], [2, 3], [4, 5]]`,
which is the wrong matrix, and no error would tell you. A view has to be gathered into logical
order first, and `to_vec` does exactly that. If the tensor is already contiguous, `as_slice` gives
you the buffer directly and you skip a copy:

```rust,ignore
match t.as_slice() {
    Some(dense) => GpuTensor::from_host(gpu, dense, t.shape()),
    None => GpuTensor::from_host(gpu, &t.to_vec(), t.shape()),
}
```

Real libraries make the same choice: PyTorch's `.cuda()` on a non-contiguous tensor copies it,
and many kernels call `.contiguous()` first. A more advanced design passes strides to the kernel
and lets it read views directly. Try it as an extension: give the matmul kernel `lda`/`ldb`
strides, as BLAS does.

## Where the time goes

Upload, compute, download. For small matrices the two copies over PCIe cost more than the
multiply, and the CPU wins. Time `matmul_on_gpu` against `Tensor::matmul` for 64×64 and
1024×1024 and find the crossover on your machine. That's why frameworks keep tensors *on the
device* between operations instead of round-tripping each time: one upload, many kernels, one
download.

## What you built

Over the capstone:

- an allocator, which counted every byte so you could prove your views were free;
- a strided tensor library with broadcasting, reductions, a parallel matmul and a derive macro;
- reverse-mode autodiff that trains a network;
- CUDA kernels, from elementwise ops to a tiled matmul, and now the bridge between them.

That's the skeleton of a deep-learning framework, written from scratch in Rust.

## See also

- [cudarc](https://docs.rs/cudarc): the CUDA bindings you used
- [Candle](https://github.com/huggingface/candle) and [Burn](https://burn.dev): Rust frameworks
  built on these same ideas
- [How to optimize a CUDA matmul kernel](https://siboehm.com/articles/22/CUDA-MMM): where to go
  after tiling
