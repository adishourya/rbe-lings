# Matrix multiplication, the naive way

Matrix multiplication is *the* GPU workload: neural networks spend most of their time in it. For
an `m x k` matrix `a` and a `k x n` matrix `b`, the product `c = a @ b` is `m x n` with

```text
c[i][j] = sum over p of a[i][p] * b[p][j]      (p = 0 .. k)
```

That's `m * n * k` multiply-adds: a billion for two 1024 x 1024 matrices. Each output element is
independent of the others, so the natural mapping is one thread per element of `c`.

## Row-major indexing

All our tensors are row-major: element `[i][j]` of an `r x c` matrix is at `i * c + j`. So:

```text
a[i][p] = a[i * k + p]
b[p][j] = b[p * n + j]
c[i][j] = c[i * n + j]
```

Getting a `k` and an `n` swapped here is the most common bug; square test matrices hide it,
which is why the tests use shapes like `17 x 33 @ 33 x 65`.

## A 2-D grid

Blocks and grids can be 2-D, which matches a matrix. Use x for columns and y for rows:

```c
extern "C" __global__ void matmul_naive(const float* a, const float* b, float* c,
                                        unsigned int m, unsigned int k, unsigned int n) {
    unsigned int row = blockIdx.y * blockDim.y + threadIdx.y;
    unsigned int col = blockIdx.x * blockDim.x + threadIdx.x;
    if (row < m && col < n) {
        float acc = 0.0f;
        for (unsigned int p = 0; p < k; ++p) acc += a[row * k + p] * b[p * n + col];
        c[row * n + col] = acc;
    }
}
```

```rust,ignore
let cfg = LaunchConfig {
    grid_dim: (n.div_ceil(16), m.div_ceil(16), 1),  // x: columns, y: rows
    block_dim: (16, 16, 1),                         // 256 threads
    shared_mem_bytes: 0,
};
```

Why x for columns? Consecutive threads of a warp have consecutive `threadIdx.x`, so with x as
the column, a warp's 32 threads (two rows of 16) read 16 neighbouring elements of `b` per row and
write 16 neighbouring elements of `c`: coalesced accesses. With x as the row, neighbouring
threads would read `b` with a stride of `n` floats, and the same kernel runs several times
slower.

The bounds check now has two halves, `row < m && col < n`: the grid is rounded up in both
dimensions.

## Shapes in Rust

The host function checks that both tensors are 2-D and the inner dimensions agree. Slice patterns
make that neat:

```rust
fn dims(a: &[usize], b: &[usize]) -> Option<(usize, usize, usize)> {
    match (a, b) {
        (&[m, k], &[k2, n]) if k == k2 => Some((m, k, n)),
        _ => None,
    }
}

fn main() {
    assert_eq!(dims(&[2, 3], &[3, 4]), Some((2, 3, 4)));
    assert_eq!(dims(&[2, 3], &[2, 3]), None);
    assert_eq!(dims(&[6], &[6, 1]), None);
}
```

Edge cases: if `m` or `n` is 0, the result is empty and there is nothing to launch (a 0-block grid
is an error). If `k` is 0 but `m, n > 0`, the result is an `m x n` matrix of zeros, the empty sum,
and the kernel handles it already: the loop runs zero times.

## How fast is it?

On this GPU the naive kernel runs a 1024 x 1024 product in a few milliseconds, several hundred
GFLOP/s: hundreds of times a simple CPU loop. But it's far from the card's peak (about 15
TFLOP/s for `f32`). Every multiply-add reads two floats from global memory, so the kernel is
limited by memory bandwidth, not arithmetic. And it's wasteful: every element of `a` is read by
`n` different threads, every element of `b` by `m`. The next milestone fixes that with shared
memory.

## Your task

The `matmul_naive` kernel in `gpu/kernels/matmul.cu` and `matmul_naive` in `matmul.rs` (shape
errors are `GpuError::Shape`). Use `TILE` (16) for the block size; milestone 5 needs it to be the
tile size too.

## Traps

- **Swapped `k`/`n`** in an index: invisible with square matrices.
- **Grid x/y swapped** with the kernel's row/col: works for square shapes only.
- **Integer overflow**: `row * k` is `unsigned int`; fine up to 4 billion elements, which is more
  than this GPU's memory.

## See also

- [CUDA C++ Programming Guide: thread hierarchy](https://docs.nvidia.com/cuda/cuda-c-programming-guide/#thread-hierarchy)
- [CUDA best practices: coalesced access to global memory](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/#coalesced-access-to-global-memory)
- The Reference: [slice patterns](https://doc.rust-lang.org/reference/patterns.html#slice-patterns)
