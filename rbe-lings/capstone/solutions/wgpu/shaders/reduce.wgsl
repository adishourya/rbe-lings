// A tree reduction in workgroup memory.
//
// Workgroup g sums x[g * SIZE .. (g + 1) * SIZE], treating elements at or past n as 0, and writes
// the result to out[g].

const SIZE: u32 = 256; // a power of two; must match GROUP in src/ops.rs

struct Params {
    n: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> x: array<f32>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

// One copy per workgroup, shared by its invocations.
var<workgroup> cache: array<f32, SIZE>;

@compute @workgroup_size(SIZE)
fn group_sum(
    @builtin(global_invocation_id) global: vec3<u32>,
    @builtin(local_invocation_id) local: vec3<u32>,
    @builtin(workgroup_id) group: vec3<u32>,
) {
    let me = local.x;
    if global.x < params.n {
        cache[me] = x[global.x];
    } else {
        cache[me] = 0.0;
    }
    workgroupBarrier();

    // Fold the upper half onto the lower half until one value is left. The barrier is outside the
    // `if`: every invocation of the workgroup must reach it.
    for (var stride = SIZE / 2; stride > 0; stride /= 2) {
        if me < stride {
            cache[me] += cache[me + stride];
        }
        workgroupBarrier();
    }

    if me == 0 {
        out[group.x] = cache[0];
    }
}
