// Matrix multiplication: c (m x n) = a (m x k) * b (k x n), all row-major.
//
// Both kernels use one thread per output element: x picks the column, y the row.

#define TILE 16

// Milestone 4. Each thread computes one c[row * n + col] by walking row `row` of a and column
// `col` of b. Threads outside the m x n result do nothing.
extern "C" __global__ void matmul_naive(const float* a, const float* b, float* c,
                                        unsigned int m, unsigned int k, unsigned int n) {
    // TODO
}

// Milestone 5. Launched with blockDim = (TILE, TILE). The block walks along k one tile at a time:
// every thread loads one element of a's tile and one of b's tile into __shared__ arrays (0 when
// outside the matrices), the block synchronizes, every thread accumulates TILE products from the
// shared tiles, and the block synchronizes again before the next tile is loaded.
extern "C" __global__ void matmul_tiled(const float* a, const float* b, float* c,
                                        unsigned int m, unsigned int k, unsigned int n) {
    // TODO: __shared__ float as[TILE][TILE], bs[TILE][TILE]; ...
}
