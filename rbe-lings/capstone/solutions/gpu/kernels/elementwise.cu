// Elementwise kernels: one thread per element.
//
// `extern "C"` turns off C++ name mangling, so the host can find each kernel by its plain name.

// out[i] = a[i] + b[i] for every i < n.
extern "C" __global__ void add(const float* a, const float* b, float* out, unsigned int n) {
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;
    // The grid is rounded up to whole blocks, so the last block has threads past the end: they
    // must not touch memory.
    if (i < n) {
        out[i] = a[i] + b[i];
    }
}

// out[i] = alpha * x[i] for every i < n.
extern "C" __global__ void scale(const float* x, float alpha, float* out, unsigned int n) {
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) {
        out[i] = alpha * x[i];
    }
}

// out[i] = max(x[i], 0) for every i < n.
extern "C" __global__ void relu(const float* x, float* out, unsigned int n) {
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) {
        out[i] = fmaxf(x[i], 0.0f);
    }
}
