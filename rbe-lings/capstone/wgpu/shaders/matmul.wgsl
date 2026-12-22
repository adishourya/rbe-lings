// Matrix multiplication: c (m x n) = a (m x k) * b (k x n), all row-major.
//
// Both kernels use one invocation per output element: x picks the column, y the row.

const TILE: u32 = 16; // must match TILE in src/matmul.rs

struct Params {
    m: u32,
    k: u32,
    n: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> a: array<f32>;
@group(0) @binding(2) var<storage, read> b: array<f32>;
@group(0) @binding(3) var<storage, read_write> c: array<f32>;

// Each invocation computes one c[row * n + col] by walking row `row` of a and column `col` of b.
// Invocations outside the m x n result do nothing.
@compute @workgroup_size(TILE, TILE)
fn matmul_naive(@builtin(global_invocation_id) id: vec3<u32>) {
    // TODO: (milestone 4)
}

var<workgroup> a_tile: array<array<f32, TILE>, TILE>;
var<workgroup> b_tile: array<array<f32, TILE>, TILE>;

// The workgroup walks along k one tile at a time: every invocation loads one element of a's tile
// and one of b's (0 when outside the matrices), the workgroup waits, every invocation adds up TILE
// products from the shared tiles, and the workgroup waits again before the next tile is loaded.
@compute @workgroup_size(TILE, TILE)
fn matmul_tiled(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(local_invocation_id) local: vec3<u32>,
) {
    // TODO: (milestone 4) no early return here: every invocation must reach every barrier.
}
