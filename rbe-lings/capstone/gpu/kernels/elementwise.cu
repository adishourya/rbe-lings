// Elementwise kernels: one thread per element.
//
// `extern "C"` turns off C++ name mangling, so the host can find each kernel by its plain name.
// Each thread works out its global index from blockIdx, blockDim and threadIdx. The grid is
// rounded up to whole blocks, so some threads of the last block are past the end of the data:
// they must do nothing.

// out[i] = a[i] + b[i] for every i < n.
extern "C" __global__ void add(const float* a, const float* b, float* out, unsigned int n) {
    // TODO: compute this thread's index i and, if i < n, write the sum.
}

// out[i] = alpha * x[i] for every i < n.
extern "C" __global__ void scale(const float* x, float alpha, float* out, unsigned int n) {
    // TODO
}

// out[i] = max(x[i], 0) for every i < n.
extern "C" __global__ void relu(const float* x, float* out, unsigned int n) {
    // TODO (fmaxf is CUDA's float max)
}
