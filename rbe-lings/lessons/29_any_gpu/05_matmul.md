# Matrix multiplication on the GPU

Multiplying matrices is most of the work in machine learning, and it suits a GPU well: every element
of the result can be computed without looking at the others.

## Naive: one invocation per result

For `c = a @ b`, element `(row, col)` is row `row` of `a` times column `col` of `b`, summed up. Give
each invocation one element. The dispatch can be two-dimensional, so let x be the column and y the
row:

```wgsl
@compute @workgroup_size(16, 16)
fn matmul_naive(@builtin(global_invocation_id) id: vec3<u32>) {
    let row = id.y;
    let col = id.x;
    // if we're inside the result: add up a[row][p] * b[p][col] for p < k
}
```

WGSL has no 2-D arrays of a size chosen at run time. As in your tensor library, it's one long array
in row-major order: `a[row][p]` is `a[row * k + p]`.

A workgroup is 16 × 16 = 256 invocations. An `m × n` result needs `n.div_ceil(16)` workgroups in x
and `m.div_ceil(16)` in y.

## The problem: reading everything many times

The arithmetic is cheap and main GPU memory is slow. In the naive version all 16 invocations in one
row of a workgroup read the *same* row of `a`, each for itself. The same goes for the columns of
`b`. Nearly every read is a repeat.

## Tiled: read once, share

So let the workgroup read together. Walk along `k` in steps of 16. At each step:

1. every invocation loads **one** element of a 16 × 16 tile of `a` and one of `b` into workgroup
   memory;
2. barrier;
3. every invocation adds up its 16 products, reading only the fast shared tiles;
4. barrier, then on to the next tile.

```text
          k →                      n →
      ┌──┬──┬──┐               ┌──┬──┐
  m   │  │██│  │   a       k   │  │  │   b       ██ = the tiles in workgroup memory
  ↓   ├──┼──┼──┤           ↓   ├──┼──┤                at step 2
      │  │  │  │               │██│  │
      └──┴──┴──┘               ├──┼──┤
                               │  │  │
                               └──┴──┘
```

For each step a workgroup now reads 256 + 256 elements from main memory instead of 16 × 256 × 2:
sixteen times fewer.

How much it helps depends on the GPU, since many cache repeated reads by themselves. For 1024 × 1024
on a laptop RTX 4070, this course measured 33 ms naive and 3.2 ms tiled. On a software driver, with
256 × 256, the two were nearly equal: 11.9 and 9.8 ms. There, "workgroup memory" is ordinary memory.

This is the same idea as *cache blocking* on a CPU, mentioned in the tensor chapter: work in pieces
that fit in the fast memory.

## Your task

Both kernels in `shaders/matmul.wgsl`, and `matmul_naive` and `matmul_tiled` in `src/matmul.rs`. The
Rust half is the same for both, so write it once.

See the timings:

```sh
cd capstone
cargo test -p rbe-wgpu --test m4_matmul -- --nocapture timed
```

## Traps

- **Returning early in the tiled kernel.** An invocation outside the result must still load its part
  of the tiles and reach every barrier. Check the bounds at each load, and at the final store.
- **Swapping x and y.** With square matrices the mistake can hide. The tests use other shapes.
- **Timing too early.** `dispatch` returns at once. Wait before you stop the clock.

## See also

- [WGSL address spaces](https://www.w3.org/TR/WGSL/#address-space)
- [WebGPU fundamentals: compute
  shaders](https://webgpufundamentals.org/webgpu/lessons/webgpu-compute-shaders.html)
