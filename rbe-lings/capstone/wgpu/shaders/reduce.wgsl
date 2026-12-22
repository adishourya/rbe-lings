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
    // TODO:
    // 1. load this invocation's element (or 0 past n) into cache[local.x]; workgroupBarrier();
    // 2. for stride = SIZE / 2, /4, ..., 1: invocations below stride add cache[me + stride] into
    //    cache[me]; workgroupBarrier() after every step, reached by *every* invocation;
    // 3. invocation 0 writes cache[0] to out[group.x].
}
