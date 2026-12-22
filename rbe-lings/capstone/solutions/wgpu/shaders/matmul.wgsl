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
    let row = id.y;
    let col = id.x;
    if row >= params.m || col >= params.n {
        return;
    }
    var acc = 0.0;
    for (var p = 0u; p < params.k; p++) {
        acc += a[row * params.k + p] * b[p * params.n + col];
    }
    c[row * params.n + col] = acc;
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
    let row = id.y;
    let col = id.x;
    let ty = local.y;
    let tx = local.x;
    var acc = 0.0;
    // No early return: an invocation outside the result still loads its part of the tiles, and
    // still has to reach every barrier.
    for (var start = 0u; start < params.k; start += TILE) {
        a_tile[ty][tx] = 0.0;
        if row < params.m && start + tx < params.k {
            a_tile[ty][tx] = a[row * params.k + start + tx];
        }
        b_tile[ty][tx] = 0.0;
        if start + ty < params.k && col < params.n {
            b_tile[ty][tx] = b[(start + ty) * params.n + col];
        }
        workgroupBarrier();
        for (var p = 0u; p < TILE; p++) {
            acc += a_tile[ty][p] * b_tile[p][tx];
        }
        workgroupBarrier();
    }
    if row < params.m && col < params.n {
        c[row * params.n + col] = acc;
    }
}
