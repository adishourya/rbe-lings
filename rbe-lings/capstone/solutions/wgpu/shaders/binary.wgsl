// Elementwise kernels with two inputs: one invocation per element.
//
// The dispatch is rounded up to whole workgroups, so some invocations of the last one are past the
// end of the data: they must do nothing.

struct Params {
    n: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> a: array<f32>;
@group(0) @binding(2) var<storage, read> b: array<f32>;
@group(0) @binding(3) var<storage, read_write> out: array<f32>;

// out[i] = a[i] + b[i] for every i < n.
@compute @workgroup_size(256)
fn add(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i < params.n {
        out[i] = a[i] + b[i];
    }
}
