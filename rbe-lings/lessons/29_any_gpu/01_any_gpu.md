# A GPU program for any GPU

A CPU core is built to run *one* thread as fast as possible. A GPU spends its transistors the other
way: thousands of simple lanes, each slow, all working at once. If the job is "do the same thing to
a million numbers", the GPU wins by a wide margin. If it's "follow this linked list", the CPU does.

Nearly every computer has a GPU. Laptops and phones have one built into the processor, made by
Intel, AMD, Apple, Qualcomm or ARM. You don't need a gaming card for this chapter.

## Why not CUDA?

CUDA is the best-known way to program GPUs, and most machine-learning code uses it. It belongs to
NVIDIA and only runs on NVIDIA cards. Other vendors have their own systems, so the same kernel used
to be written again for each.

This chapter uses [`wgpu`](https://docs.rs/wgpu), a Rust library with one API over all of them:

| Your computer | What wgpu talks to |
| --- | --- |
| Linux, any GPU | Vulkan |
| Windows, any GPU | Direct3D 12, or Vulkan |
| Mac | Metal |
| No GPU | a *software driver* that runs the kernels on your CPU |

It implements WebGPU, a standard made by the browser companies together, and it is what Firefox
uses. Kernels are written in WGSL, the WebGPU shading language. wgpu translates them into whatever
your driver understands.

What you give up: CUDA has more features, more libraries, and tools tuned for one brand of hardware.
The ideas are the same, though. The optional last chapter does the same exercises in CUDA, for those
with an NVIDIA card.

## Which driver will I get?

`adapter.rs` (written for you) lists every driver that can run compute kernels and takes the fastest
kind. The first test prints its choice. If it finds none, read `capstone/wgpu/README.md`. Usually
one package is missing.

With a software driver everything works, only without the speed. The next exercises are about
*correct* parallel code, and that you can learn on anything.

## The words

A *kernel* (WebGPU says *compute shader*) is a function the GPU runs many times at once. Each run is
an *invocation*. Invocations come in *workgroups* that can cooperate, and one *dispatch* starts many
workgroups.

```wgsl
@group(0) @binding(0) var<storage, read_write> x: array<f32>;

@compute @workgroup_size(256)                      // 256 invocations per workgroup
fn add_one(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x < arrayLength(&x) {                    // my number among all invocations
        x[id.x] += 1.0;
    }
}
```

You don't write the loop. You write its body, and the dispatch says how many times it runs.

- To cover `n` elements you dispatch whole workgroups, rounded *up*. The last one usually has
  invocations with nothing to do, so every kernel checks its bounds.
- Invocations of one workgroup share fast memory and can wait for each other. Different workgroups
  can't wait for each other, and run in no particular order.

## Compared with threads

In the last chapter you started 8 threads and gave each a big chunk. On a GPU you start a million
invocations and give each *one element*. Starting them costs almost nothing, because the hardware
does it. But they are weaker: no heap, no recursion, no strings, and invocations that take different
branches of an `if` slow each other down, because groups of them run in lockstep.

## See also

- [WebGPU fundamentals: compute
  shaders](https://webgpufundamentals.org/webgpu/lessons/webgpu-compute-shaders.html)
- [The `wgpu` crate](https://docs.rs/wgpu) and [its adapter
  types](https://docs.rs/wgpu/latest/wgpu/enum.DeviceType.html)
