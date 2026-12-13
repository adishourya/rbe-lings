# Reduction: summing in parallel

Elementwise kernels are *embarrassingly parallel*: no thread needs another's result. A sum is the
opposite: every element contributes to one number. A single thread adding a million values would
use one lane out of 4608. The fix is to sum in a *tree*: pairs, then pairs of pairs, so `n` values
need only `log2(n)` rounds.

## A tree in shared memory

Each block sums its own chunk of the input into one *partial sum*. Its threads work in
**shared memory**, the block's on-chip scratchpad:

```c
extern "C" __global__ void block_sum(const float* x, float* partial, unsigned int n) {
    extern __shared__ float cache[];  // blockDim.x floats, sized at launch
    unsigned int tid = threadIdx.x;
    unsigned int i = blockIdx.x * blockDim.x + tid;

    cache[tid] = (i < n) ? x[i] : 0.0f;  // load, padding with 0
    __syncthreads();

    for (unsigned int stride = blockDim.x / 2; stride > 0; stride >>= 1) {
        if (tid < stride) cache[tid] += cache[tid + stride];
        __syncthreads();
    }
    if (tid == 0) partial[blockIdx.x] = cache[0];
}
```

With 8 threads, the rounds look like this (`c` is `cache`):

```text
stride 4: c[0]+=c[4]  c[1]+=c[5]  c[2]+=c[6]  c[3]+=c[7]
stride 2: c[0]+=c[2]  c[1]+=c[3]
stride 1: c[0]+=c[1]                      -> c[0] is the block's sum
```

- `extern __shared__ float cache[];` declares *dynamic* shared memory: its size isn't in the
  kernel but in the launch, `LaunchConfig { shared_mem_bytes: block * 4, .. }`. Forget that and
  every access to `cache` is out of bounds.
- `__syncthreads()` is a barrier for the whole block: no thread passes it until all have reached
  it, and their shared-memory writes are visible afterwards. Without the barrier, thread 0 could
  read `cache[4]` before thread 4 has stored it.

## The barrier rule

**Every thread of the block must reach every `__syncthreads()`.** Putting it inside
`if (tid < stride) { ...; __syncthreads(); }` is undefined behaviour: the threads that skipped the
`if` never arrive, and the block may hang or silently compute garbage. The same goes for an early
`return` of out-of-range threads before a barrier. That's why out-of-range threads *load a 0*
instead of returning: they take part in every round and contribute nothing.

## Sizes that aren't a power of two

The halving loop needs `blockDim.x` to be a power of two (256 is), or it would skip an element at
an odd step. But `n` can be anything: the last block loads zeros past the end, and 0 is the
identity of `+`, so the padding changes nothing.

## Many blocks: reduce again

One launch turns `n` values into `ceil(n / 256)` partial sums. Those are still on the device, so
launch the same kernel on them, and repeat until one value is left:

```text
1_000_000 -> 3907 -> 16 -> 1
```

Three launches, and only the final four bytes are copied to the host. (Copying the 3907 partials
back and summing on the CPU would also work, at the price of a larger copy.) In Rust this is a
loop that keeps the latest `CudaSlice<f32>` of partial sums, allocating each new one with
`alloc_zeros(blocks)`.

## Float tolerance

Floating-point addition is not associative: `(a + b) + c` can differ from `a + (b + c)` in the
last bits. The tree adds in a different order than a `for` loop, so the GPU and CPU sums of random
data differ slightly, and neither is "the" right answer. (The tree is actually the *more*
accurate one: each value goes through about `log2(n)` additions instead of up to `n`, so rounding
errors stay small.) The tests compare against an `f64` reference with a relative tolerance, and
use small integers where an exact answer is expected: integers up to 2^24 add exactly in `f32` in
any order.

## Your task

The kernel body in `gpu/kernels/reduce.cu` and `reduce::sum` in `reduce.rs` (empty tensor: 0.0).
A test also launches `block_sum` directly with block sizes 64, 128 and 256, so use `blockDim.x`,
not a hard-coded 256.

## Traps

- **`__syncthreads()` inside a branch** that not all threads take.
- **Forgetting the shared-memory size** in the launch config.
- **Reusing the input as the output** across passes: blocks run in any order, so a block could
  overwrite values another block hasn't read yet. Each pass writes a fresh buffer.

## See also

- Mark Harris, [Optimizing Parallel Reduction in CUDA](https://developer.download.nvidia.com/assets/cuda/files/reduction.pdf) (seven versions of this kernel, each faster)
- [CUDA C++ Programming Guide: shared memory](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#shared-memory)
- [`__syncthreads`](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#synchronization-functions)
- [`f32`](https://doc.rust-lang.org/std/primitive.f32.html), and Goldberg's [What Every Computer Scientist Should Know About Floating-Point Arithmetic](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html)
