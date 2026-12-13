# Tiled matrix multiplication

The naive kernel reads every element of `a` from global memory `n` times and every element of
`b` `m` times. Global memory is slow; shared memory is fast and shared by a block. So: let a block
load a piece of `a` and a piece of `b` into shared memory *once*, and have all its threads use them
from there.

## The idea

A `TILE x TILE` block computes a `TILE x TILE` tile of `c`. That tile needs a `TILE`-row strip of
`a` and a `TILE`-column strip of `b`, both `k` long. Cut the strips into `TILE x TILE` tiles and
walk along `k`:

```text
for each step t along k:
    every thread loads ONE element of a's tile t and ONE element of b's tile t into shared memory
    barrier                    -- the tiles are complete
    every thread does TILE multiply-adds from the shared tiles
    barrier                    -- everyone is done before the tiles are overwritten
```

Each value loaded from global memory is now used `TILE` times. With `TILE = 16`, global traffic
drops 16-fold; the inner loop runs out of shared memory, which is about as fast as registers.

## The kernel

```c
#define TILE 16

extern "C" __global__ void matmul_tiled(const float* a, const float* b, float* c,
                                        unsigned int m, unsigned int k, unsigned int n) {
    __shared__ float as[TILE][TILE];
    __shared__ float bs[TILE][TILE];
    unsigned int tx = threadIdx.x, ty = threadIdx.y;
    unsigned int row = blockIdx.y * TILE + ty, col = blockIdx.x * TILE + tx;

    float acc = 0.0f;
    for (unsigned int t = 0; t < (k + TILE - 1) / TILE; ++t) {
        // load: thread (ty, tx) fetches a[row][t*TILE + tx] and b[t*TILE + ty][col], or 0
        // __syncthreads();
        // for p in 0..TILE: acc += as[ty][p] * bs[p][tx];
        // __syncthreads();
    }
    if (row < m && col < n) c[row * n + col] = acc;
}
```

(The loads are yours to write.) Notes:

- `__shared__ float as[TILE][TILE];` is *static* shared memory: its size is known at compile time,
  so the launch's `shared_mem_bytes` stays 0. Contrast with the reduction's `extern __shared__`.
- The kernel assumes `blockDim = (TILE, TILE)`: launch it with exactly that.
- Loading `a[row][t*TILE + tx]`: the 16 threads with consecutive `tx` read 16 consecutive floats.
  Loading `b[t*TILE + ty][col]`: same. Both loads are coalesced.

## Ragged edges, and the barrier rule again

`m`, `n` and `k` needn't be multiples of `TILE`. At the edges, part of a tile lies outside the
matrix. Threads whose element is outside **load 0 instead**: 0 contributes nothing to the dot
product, so the inner loop can always run `TILE` steps without its own bounds check.

And they must *not* return early. A thread with `row >= m` still has to load its share of `b`'s
tile for the others, and must reach both `__syncthreads()` in every iteration. Only the final
store is guarded by `row < m && col < n`.

## The second barrier

It's tempting to drop the second `__syncthreads()`. But then a fast thread can start the next
iteration and overwrite `as[ty][tx]` while a slow thread of the same block is still reading the
old tile. That gives a *race*: results that are wrong only sometimes, on some sizes. Shared
memory needs a barrier both after writing (before anyone reads) and after reading (before anyone
overwrites).

## Timing it

The milestone test times both kernels on 1024 x 1024 matrices and prints the result; run it with
`cargo test -p rbe-gpu --test m5_matmul_tiled -- --nocapture` to see it. Timing GPU code from the
host needs care:

```rust,ignore
f(&gpu, &a, &b)?;             // warm-up: compiles the kernel, wakes the GPU from idle clocks
gpu.synchronize()?;
let start = Instant::now();
for _ in 0..reps { f(&gpu, &a, &b)?; }
gpu.synchronize()?;           // launches are async: wait before reading the clock
let ms = start.elapsed().as_secs_f64() * 1e3 / reps as f64;
```

Expect the tiled kernel to be faster, but by how much depends on the GPU: modern GPUs cache
global memory in L1/L2, which already helps the naive kernel a lot (on this RTX 4070 the speed-up
is about 1.5x). The test doesn't assert on speed. Real libraries (cuBLAS) go much further: each
thread computes several outputs from registers, tiles are double-buffered, and tensor cores do
the multiply-adds. They reach 10-20x the naive kernel.

## Your task

The `matmul_tiled` kernel in `gpu/kernels/matmul.cu`, and `matmul_tiled` in `matmul.rs`: the same
checks and launch shape as `matmul_naive`, so this is a good time to share a helper between them.

## Traps

- **An early `return`** for out-of-range threads: deadlock or garbage.
- **Missing the second barrier**: a race that tests may catch only on some sizes.
- **Mixing up `as[ty][p]` and `as[p][ty]`**: the a tile is read along a row, the b tile down a
  column.

## See also

- [CUDA C++ Programming Guide: shared memory (with this exact example)](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#shared-memory)
- Simon Boehm, [How to optimize a CUDA matmul kernel](https://siboehm.com/articles/22/CUDA-MMM)
- [`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html)
