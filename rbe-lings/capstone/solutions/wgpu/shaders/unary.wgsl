// Elementwise kernels with one input: one invocation per element.

struct Params {
    n: u32,
    alpha: f32, // used by scale only
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> x: array<f32>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

// out[i] = alpha * x[i] for every i < n.
@compute @workgroup_size(256)
fn scale(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i < params.n {
        out[i] = params.alpha * x[i];
    }
}

// out[i] = max(x[i], 0) for every i < n.
@compute @workgroup_size(256)
fn relu(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i < params.n {
        out[i] = max(x[i], 0.0);
    }
}
