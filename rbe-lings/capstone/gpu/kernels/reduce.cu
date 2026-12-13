// A shared-memory tree reduction.
//
// Block b sums x[b * blockDim.x .. (b + 1) * blockDim.x] (treating elements at or past n as 0) and
// writes the result to partial[b]. blockDim.x must be a power of two, and the launch must give the
// block blockDim.x * sizeof(float) bytes of dynamic shared memory.

extern "C" __global__ void block_sum(const float* x, float* partial, unsigned int n) {
    // Dynamic shared memory: its size comes from the launch configuration, not from here.
    extern __shared__ float cache[];

    // TODO:
    // 1. each thread loads its element (or 0 past n) into cache[threadIdx.x]; __syncthreads();
    // 2. for stride = blockDim.x / 2, /4, ..., 1: threads below stride add cache[tid + stride]
    //    into cache[tid]; __syncthreads() after every step, reached by *every* thread;
    // 3. thread 0 writes cache[0] to partial[blockIdx.x].
}
