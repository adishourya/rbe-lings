# Working together: a sum

Elementwise kernels are easy because the invocations ignore each other. A sum needs them to
cooperate. On the CPU you gave each thread a chunk and added up the partial results. The same plan
works here, except that a "chunk" has 256 invocations working on it at once.

## A knockout tournament

Load 256 values into memory the workgroup shares. Then fold the upper half onto the lower half, and
again, until one is left. With 8 values:

```text
 3   1   4   1 | 5   9   2   6     stride 4: cache[i] += cache[i + 4]  for i < 4
 8  10 | 6   7                     stride 2: cache[i] += cache[i + 2]  for i < 2
14 |17                             stride 1: cache[i] += cache[i + 1]  for i < 1
31
```

Like a knockout tournament: 256 players need only 8 rounds, because each round plays all its matches
at the same time. A loop would take 255 steps.

## Workgroup memory

```wgsl
var<workgroup> cache: array<f32, 256>;
```

Every workgroup gets its own copy, shared by its invocations. It's small and very fast, a bit like a
CPU's cache, except that you decide what goes in. The program that started the kernel can't see it.

## Barriers

There's a catch. Invocation 0 adds `cache[4]` in the first round. What if invocation 4 hasn't loaded
its value yet? So everyone waits:

```wgsl
workgroupBarrier();
```

No invocation of the workgroup continues until all of them have arrived, and what they wrote to
workgroup memory is visible to all. You need one after loading and one after every round.

On the CPU, `join` did this job. Rust also has `std::sync::Barrier`, which does the same between
threads.

**Every invocation must reach every barrier**, including those that sit a round out. So the barrier
goes *outside* the `if`:

```wgsl
for (var stride = SIZE / 2; stride > 0; stride /= 2) {
    if me < stride {
        cache[me] += cache[me + stride];
    }
    workgroupBarrier();      // not inside the `if`
}
```

The borrow checker doesn't cover this: WGSL invocations share memory much as C threads do. A missing
barrier compiles, and may even give the right answer on your GPU and the wrong one on another. For
parallel code, "it worked when I tried it" proves little.

## One pass isn't enough

A pass turns `n` values into `ceil(n / 256)` partial sums, still on the GPU. Run it again on those,
until one value is left. A million values take three passes: 1 000 000 → 3907 → 16 → 1. Only the
last value is copied back.

## Your task

`group_sum` in `shaders/reduce.wgsl` and `sum` in `src/reduce.rs`.

## Traps

- **Past the end.** The last workgroup is usually only partly full. Load `0.0` there: the identity
  of addition, as in the last chapter.
- **`out[group.x]`** needs the *workgroup's* number, not the invocation's.
- **Waiting between passes.** Not needed. The queue runs passes in order, and wgpu makes sure one
  sees what the last one wrote.

## See also

- [WGSL: `workgroupBarrier`](https://www.w3.org/TR/WGSL/#workgroupBarrier-builtin)
- [`std::sync::Barrier`](https://doc.rust-lang.org/std/sync/struct.Barrier.html), the CPU version
