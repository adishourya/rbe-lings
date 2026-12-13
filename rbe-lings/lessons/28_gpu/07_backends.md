# One API, two backends

You now have the same operations twice: the GPU functions of this part, and the CPU loops the
tests use as references. Real tensor libraries (PyTorch, candle, burn) let the same model code run
on either. In Rust, the tool for that is a trait with an *associated type*.

## The trait

```rust,ignore
pub trait Backend {
    type Tensor;   // each backend chooses its own tensor type

    fn name(&self) -> &'static str;
    fn tensor(&self, data: &[f32], shape: &[usize]) -> Result<Self::Tensor, GpuError>;
    fn to_host(&self, t: &Self::Tensor) -> Vec<f32>;
    fn shape<'t>(&self, t: &'t Self::Tensor) -> &'t [usize];
    fn add(&self, a: &Self::Tensor, b: &Self::Tensor) -> Result<Self::Tensor, GpuError>;
    fn scale(&self, x: &Self::Tensor, alpha: f32) -> Result<Self::Tensor, GpuError>;
    fn relu(&self, x: &Self::Tensor) -> Result<Self::Tensor, GpuError>;
    fn matmul(&self, a: &Self::Tensor, b: &Self::Tensor) -> Result<Self::Tensor, GpuError>;
    fn sum(&self, x: &Self::Tensor) -> Result<f32, GpuError>;
}
```

Why an associated type rather than a generic parameter `Backend<T>`? Because each backend has
exactly *one* tensor type: the CPU's is a `Vec` on the host, CUDA's a `GpuTensor` on the device.
An associated type says "the implementation decides", and callers write `B::Tensor` without
naming it. A generic parameter would allow one backend to implement the trait for many tensor
types, which isn't what we mean.

Why methods on `&self` rather than on the tensor? The backend carries state: `Cuda` owns the
`Gpu` (context, stream, compiled kernels), and every operation needs it. The CPU backend is a
zero-sized `struct Cpu;` and costs nothing to pass around.

## Code written once

```rust,ignore
fn layer<B: Backend>(be: &B, x: &B::Tensor, w: &B::Tensor) -> Result<B::Tensor, GpuError> {
    be.relu(&be.matmul(x, w)?)
}

let y_cpu = layer(&Cpu, &cpu_x, &cpu_w)?;
let y_gpu = layer(&cuda, &gpu_x, &gpu_w)?;
```

`layer` is *monomorphised*: the compiler generates one copy for `Cpu` and one for `Cuda`, each
calling its backend's methods directly, with no virtual calls. The milestone test runs a small
two-layer network through one generic function on both backends and compares the outputs.

A short, self-contained taste of the same pattern, runnable here:

```rust
trait Backend {
    type Tensor;
    fn from_vec(&self, v: Vec<f32>) -> Self::Tensor;
    fn double(&self, t: &Self::Tensor) -> Self::Tensor;
    fn to_vec(&self, t: &Self::Tensor) -> Vec<f32>;
}

struct Plain;
impl Backend for Plain {
    type Tensor = Vec<f32>;
    fn from_vec(&self, v: Vec<f32>) -> Vec<f32> { v }
    fn double(&self, t: &Vec<f32>) -> Vec<f32> { t.iter().map(|x| 2.0 * x).collect() }
    fn to_vec(&self, t: &Vec<f32>) -> Vec<f32> { t.clone() }
}

fn quadruple<B: Backend>(be: &B, v: Vec<f32>) -> Vec<f32> {
    let t = be.from_vec(v);
    be.to_vec(&be.double(&be.double(&t)))
}

fn main() {
    println!("{:?}", quadruple(&Plain, vec![1.0, 2.5]));
}
```

## Can it be `dyn Backend`?

Not as is: a trait object must fix its associated types (`dyn Backend<Tensor = GpuTensor>`), and
then it can only ever be the CUDA backend. Choosing the backend at run time needs a tensor type
that can be either (an `enum` of the two). Static dispatch is the right default here: the backend
is chosen once, and every call is a direct one.

## Errors agree too

Both backends must reject the same bad input the same way: wrong data length, `add` on different
shapes, `matmul` with mismatched or non-2-D shapes all give `GpuError::Shape`. The CPU backend
uses the same checks as the GPU functions, so share the shape logic or copy it carefully.

## Your task

In `gpu/src/backend.rs`, implement `Backend` for `Cpu` (plain loops or iterators over
`CpuTensor::data`; any correct `matmul` loop order will do) and for `Cuda` (each method calls the
function from earlier milestones with `self.gpu`; use the tiled matmul).

## Traps

- **Comparing floats exactly** between backends: elementwise ops agree exactly, but `matmul` and
  `sum` add in different orders. The tests use tolerances there.
- **Lifetimes on `shape`**: the returned slice borrows from the tensor, not from the backend,
  hence `fn shape<'t>(&self, t: &'t Self::Tensor) -> &'t [usize]`.

## See also

- The Book: [associated types](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#associated-types)
- The Reference: [associated items](https://doc.rust-lang.org/reference/items/associated-items.html)
- [Rust by Example: associated types](https://doc.rust-lang.org/rust-by-example/generics/assoc_items/types.html)
- [candle](https://github.com/huggingface/candle), a Rust tensor library with CPU and CUDA backends
