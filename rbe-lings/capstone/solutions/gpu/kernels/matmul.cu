// Matrix multiplication: c (m x n) = a (m x k) * b (k x n), all row-major.
//
// Both kernels use one thread per output element: x picks the column, y the row.

#define TILE 16

// Each thread reads a whole row of a and a whole column of b from global memory.
extern "C" __global__ void matmul_naive(const float* a, const float* b, float* c,
                                        unsigned int m, unsigned int k, unsigned int n) {
    unsigned int row = blockIdx.y * blockDim.y + threadIdx.y;
    unsigned int col = blockIdx.x * blockDim.x + threadIdx.x;
    if (row < m && col < n) {
        float acc = 0.0f;
        for (unsigned int p = 0; p < k; ++p) {
            acc += a[row * k + p] * b[p * n + col];
        }
        c[row * n + col] = acc;
    }
}

// The block (TILE x TILE threads) walks along k one TILE x TILE tile at a time. Each thread loads
// one element of the a tile and one of the b tile into shared memory, and then every thread reads
// TILE values from each tile: every value loaded from global memory is used TILE times.
// Launch with blockDim = (TILE, TILE).
extern "C" __global__ void matmul_tiled(const float* a, const float* b, float* c,
                                        unsigned int m, unsigned int k, unsigned int n) {
    __shared__ float as[TILE][TILE];
    __shared__ float bs[TILE][TILE];

    unsigned int tx = threadIdx.x, ty = threadIdx.y;
    unsigned int row = blockIdx.y * TILE + ty;
    unsigned int col = blockIdx.x * TILE + tx;

    float acc = 0.0f;
    for (unsigned int t = 0; t < (k + TILE - 1) / TILE; ++t) {
        // Threads outside the matrices still load (a zero) and still reach both barriers: a thread
        // that returned early would leave the others waiting at __syncthreads forever.
        unsigned int ac = t * TILE + tx;
        unsigned int br = t * TILE + ty;
        as[ty][tx] = (row < m && ac < k) ? a[row * k + ac] : 0.0f;
        bs[ty][tx] = (br < k && col < n) ? b[br * n + col] : 0.0f;
        __syncthreads();  // the tiles are complete before anyone reads them

        for (unsigned int p = 0; p < TILE; ++p) {
            acc += as[ty][p] * bs[p][tx];
        }
        __syncthreads();  // everyone is done reading before the next loads overwrite them
    }

    if (row < m && col < n) {
        c[row * n + col] = acc;
    }
}
