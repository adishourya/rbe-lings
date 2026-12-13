# rbe-gpu: GPU kernels with CUDA

Part 4 of the capstone. You write CUDA C kernels (`kernels/*.cu`, compiled at run time by NVRTC)
and the Rust host code that launches them through [cudarc](https://docs.rs/cudarc).

| Milestone | Test | You edit |
|---|---|---|
| gpu_m1: device, stream, `GpuTensor` | `m1_memory` | `src/device.rs`, `src/tensor.rs` |
| gpu_m2: elementwise add, scale, relu | `m2_elementwise` | `kernels/elementwise.cu`, `src/ops.rs`, `src/device.rs` (`compile`) |
| gpu_m3: shared-memory tree reduction | `m3_reduce` | `kernels/reduce.cu`, `src/reduce.rs` |
| gpu_m4: naive matmul | `m4_matmul_naive` | `kernels/matmul.cu`, `src/matmul.rs` |
| gpu_m5: tiled matmul, timed | `m5_matmul_tiled` | `kernels/matmul.cu`, `src/matmul.rs` |
| gpu_m6: `Backend` trait, CPU and CUDA | `m6_backend` | `src/backend.rs` |

Run a milestone from `capstone/` (the tutor does the same when you submit):

```sh
cargo test -p rbe-gpu --test m1_memory
cargo test -p rbe-gpu --test m5_matmul_tiled -- --nocapture   # to see the timings
```

## Setup

You need an NVIDIA GPU, its driver, and NVRTC (CUDA 13). No `nvcc` and no CUDA toolkit build step:
cudarc opens `libcuda.so` and `libnvrtc.so` at run time. If either can't be found, every test
fails with a message saying which one.

### NixOS

The driver library is in `/run/opengl-driver/lib` (with `hardware.nvidia` enabled). NVRTC comes
from nixpkgs; it's unfree, so:

```sh
NIXPKGS_ALLOW_UNFREE=1 nix build --impure nixpkgs#cudaPackages.cuda_nvrtc --print-out-paths
```

Take the output path ending in `-lib` and put both directories on the library path:

```sh
export LD_LIBRARY_PATH=/run/opengl-driver/lib:/nix/store/<hash>-cuda13.5-cuda_nvrtc-13.5.37-lib/lib
```

On the machine this course was written on that is
`/nix/store/v9h0vnv00vxb7h2l7kmf1cvf34flv1al-cuda13.5-cuda_nvrtc-13.5.37-lib/lib`.

### Other Linux distributions

Install the NVIDIA driver and the CUDA toolkit 13.x (or only its NVRTC package, e.g.
`cuda-nvrtc-13-x`) from your distribution or from NVIDIA. If the tests can't find `libnvrtc.so`,
add the toolkit's library directory, usually `/usr/local/cuda/lib64`, to `LD_LIBRARY_PATH`.

### Checking

```sh
nvidia-smi                                # the driver sees the GPU
ls $(echo $LD_LIBRARY_PATH | tr : ' ') | grep -E 'libcuda.so|libnvrtc.so'
cargo test -p rbe-gpu --test m1_memory    # the test opens_the_device prints the GPU's name
```

Reference solutions are in `capstone/solutions/gpu/`.
