# rbe-gpu: GPU kernels with CUDA

Part 6 of the capstone, and optional: it needs an NVIDIA GPU. The same exercises for any GPU are in
[`capstone/wgpu`](../wgpu/README.md). You write CUDA C kernels (`kernels/*.cu`, compiled at run time by NVRTC)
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
cudarc opens `libcuda.so.1` and `libnvrtc.so.13` at run time.

You don't need to set `LD_LIBRARY_PATH`. If a library isn't on the system's library path,
`src/cuda_libs.rs` looks for it, in this order:

1. `$CUDA_PATH` and `$CUDA_HOME` (`lib64/` and `lib/`);
2. links in `capstone/` whose name starts with `.cuda` (`.cuda-nvrtc-lib/lib`, see NixOS below);
3. `/run/opengl-driver/lib` (NixOS), `/usr/local/cuda/lib64`, `/opt/cuda/lib64`, `/usr/lib/wsl/lib`;
4. the newest `cuda_nvrtc-*-lib` in `/nix/store`.

If one still can't be found, every test fails with a message saying which one.

### NixOS

The driver library is in `/run/opengl-driver/lib` (with `hardware.nvidia` enabled). NVRTC comes
from nixpkgs; it's unfree. From `capstone/`:

```sh
NIXPKGS_ALLOW_UNFREE=1 nix build --impure 'nixpkgs#cudaPackages.cuda_nvrtc.lib' -o .cuda-nvrtc
```

That makes the link `capstone/.cuda-nvrtc-lib` (git-ignored), which the crate finds. The link
is also a garbage-collector root, so `nix-collect-garbage` won't delete NVRTC.

### Other Linux distributions

Install the NVIDIA driver and the CUDA toolkit 13.x (or only its NVRTC package, e.g.
`cuda-nvrtc-13-x`) from your distribution or from NVIDIA. The default install directory,
`/usr/local/cuda`, is searched; for anywhere else, set `CUDA_PATH` to the toolkit's directory.

### Checking

```sh
nvidia-smi                                # the driver sees the GPU
cargo test -p rbe-gpu --test m1_memory    # the test opens_the_device prints the GPU's name
```

Reference solutions are in `capstone/solutions/gpu/`.
