// A shared-memory tree reduction.
//
// Block b sums x[b * blockDim.x .. (b + 1) * blockDim.x] (treating elements at or past n as 0) and
// writes the result to partial[b]. blockDim.x must be a power of two, and the launch must give the
// block blockDim.x * sizeof(float) bytes of dynamic shared memory.

extern "C" __global__ void block_sum(const float* x, float* partial, unsigned int n) {
    // Dynamic shared memory: its size comes from the launch configuration, not from here.
    extern __shared__ float cache[];

    unsigned int tid = threadIdx.x;
    unsigned int i = blockIdx.x * blockDim.x + tid;

    // Padding with 0 (the identity of +) lets every block run the same power-of-two tree, however
    // many real elements it has.
    cache[tid] = (i < n) ? x[i] : 0.0f;
    __syncthreads();

    // Halve the number of active threads each step: thread t adds in its partner t + stride.
    // The barrier is outside the `if`, so every thread of the block reaches it.
    for (unsigned int stride = blockDim.x / 2; stride > 0; stride >>= 1) {
        if (tid < stride) {
            cache[tid] += cache[tid + stride];
        }
        __syncthreads();
    }

    if (tid == 0) {
        partial[blockIdx.x] = cache[0];
    }
}
