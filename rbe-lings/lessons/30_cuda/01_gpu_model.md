# How a GPU runs code

**This chapter is optional and needs an NVIDIA GPU.** It repeats the last chapter's exercises in
CUDA, NVIDIA's own system, which gives you lower-level control. Without an NVIDIA card you've already
finished the course: nothing here is needed for anything else.

If you've done the last chapter, most of this is new words for things you know:

| wgpu / WGSL | CUDA |
| --- | --- |
| invocation | thread |
| workgroup | block |
| dispatch | launch (of a grid) |
| `var<workgroup>` | `__shared__` |
| `workgroupBarrier()` | `__syncthreads()` |
| queue | stream |

A CPU core is built to run *one* thread as fast as possible: deep pipelines, branch prediction,
big caches, out-of-order execution. A GPU spends its transistors the other way: thousands of
simple lanes that each run slowly, but all at once. An RTX 4070 Laptop GPU has 36 *streaming
multiprocessors* (SMs) of 128 lanes each, 4608 lanes in all. If your problem is "do the same thing
to a million numbers", the GPU wins by a wide margin. If it is "follow this linked list", the CPU
does.

In this part of the capstone you write that kind of code: CUDA C kernels, compiled at run time,
launched and fed from Rust. This page is the mental model; the next one gets a device talking.

## Kernels, threads, blocks and grids

A *kernel* is a function that runs on the GPU, once per thread. You launch it with a *grid* of
*blocks*, each block a group of *threads*:

```c
// CUDA C: every thread runs this body, with its own threadIdx / blockIdx.
extern "C" __global__ void add_one(float* x, unsigned int n) {
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;  // my global index
    if (i < n) {
        x[i] += 1.0f;
    }
}
```

- `threadIdx.x` is the thread's index inside its block, `blockIdx.x` the block's index inside the
  grid, `blockDim.x` the number of threads per block. The three are `(x, y, z)` triples, so a
  grid can be 1-, 2- or 3-dimensional; matrix code uses x for columns and y for rows.
- A launch of 4 blocks of 256 threads runs 1024 threads. To cover `n` elements you round *up* to
  whole blocks, so the last block usually has threads with nothing to do. That is why every
  kernel starts with a bounds check like `if (i < n)`.
- A block runs entirely on one SM, and its threads can cooperate: they share a fast scratchpad
  (*shared memory*) and can wait for each other (`__syncthreads()`). Different blocks cannot
  wait for each other, and they run in no particular order.
- A block has at most 1024 threads. The grid can have billions of blocks.

## Warps

The SM doesn't schedule threads one by one. It runs them in groups of 32 called *warps*: the 32
lanes of a warp execute the same instruction at the same time (SIMT, "single instruction,
multiple threads"). Two consequences:

- Block sizes should be multiples of 32; a block of 100 threads still occupies 4 warps.
- If threads of one warp take different sides of an `if`, the warp runs *both* sides, masking
  off the lanes that didn't take each one. This is *divergence*. A bounds check that is false
  only in the last warp costs nothing; an `if` on random data in a hot loop can halve your speed.

While one warp waits for memory, the SM switches to another that is ready, for free. GPUs hide
memory latency with *more threads*, not with caches, so a launch needs many more threads than
there are lanes.

## Memory: global, shared, registers

- **Global memory** is the GPU's DRAM (8 GB on this card). Every thread can read and write it,
  and it's fast in bandwidth (about 250 GB/s here) but slow in latency (hundreds of cycles). It is
  fastest when the 32 threads of a warp read 32 neighbouring floats: the hardware merges them
  into a few wide transactions (*coalescing*).
- **Shared memory** is a small (up to ~100 KB per SM) on-chip scratchpad, shared by the threads
  of one block and about as fast as a register file. You fill it explicitly. Milestones 3 and 5
  use it.
- **Registers** hold each thread's local variables.

And then there is the host's memory. The GPU cannot read your `Vec<f32>`: data has to be copied
over the PCIe bus, at around 25 GB/s, ten times slower than the GPU's own memory and with a fixed
cost of several microseconds per copy. Adding two vectors takes the GPU less time than copying
them there. The rule: **copy once, do a lot of work on the device, copy the result back**. A
`GpuTensor` lives on the device precisely so that a chain of operations never touches the host.

## Asynchrony

The host doesn't wait for the GPU. A kernel launch only *queues* the work on a *stream* and
returns at once; the GPU runs a stream's work in order, while the host goes on. Copying results
back to the host waits for the queue to drain. That is why GPU code is timed with a
`synchronize()` before reading the clock, and why a kernel error shows up "later", at the next
call that waits.

## How this crate reaches the GPU

You will write kernels in CUDA C, the language NVIDIA's own tools compile. They live in
`gpu/kernels/*.cu` and are embedded into the Rust binary with `include_str!`. At run time:

1. **NVRTC** (the CUDA runtime compiler, `libnvrtc.so`) compiles the source to PTX, NVIDIA's
   portable assembly language.
2. The **driver** (`libcuda.so`, installed with the graphics driver) turns the PTX into machine
   code for the exact GPU and loads it. Then we look kernels up by name and launch them.

From Rust we use the [`cudarc`](https://docs.rs/cudarc) crate: safe-ish wrappers over the driver
API and NVRTC. It is built with `dynamic-loading`, so the crate compiles anywhere and opens both
libraries only when the program runs. No `nvcc` is needed.

On this machine (NixOS, an RTX 4070 Laptop GPU of compute capability 8.9): the driver library is
in `/run/opengl-driver/lib`, and NVRTC comes from the nix store. Neither is on the default library
path, so the crate looks for them itself (`gpu/src/cuda_libs.rs`, given) before cudarc opens
them: in `$CUDA_PATH`, a `.cuda*` link in `capstone/`, the usual install directories, and the
nix store. `LD_LIBRARY_PATH` still works if you'd rather set it.

`capstone/gpu/README.md` says how to get NVRTC. If either library is
missing, the tests fail straight away with a message that says which one.

## See also

- [CUDA C++ Programming Guide: programming model](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#programming-model)
- [CUDA C++ Programming Guide: hardware implementation (SIMT, warps)](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#hardware-implementation)
- [NVRTC](https://docs.nvidia.com/cuda/nvrtc/index.html)
- [cudarc on docs.rs](https://docs.rs/cudarc)
