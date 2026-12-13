# Training a network

With tensors and gradients in place, a neural network is a few dozen lines. Milestone 4 builds
the pieces and trains a network on XOR: output 1 when exactly one of two inputs is 1. XOR is the
classic example of a problem no single linear layer can solve, and a tiny network with one
hidden layer can.

## A linear layer

A `Linear` layer maps a batch of inputs `x: [batch, inputs]` to `[batch, outputs]`:

```text
y = x · W + b        W: [inputs, outputs], b: [outputs]
```

`b` broadcasts over the batch, and its gradient is summed back over the batch by your
`unbroadcast`. `W` and `b` are leaf `Var`s: the *parameters* the optimizer changes.

Stacking linear layers alone gains nothing (a product of linear maps is linear). Put a
non-linearity between them: `Mlp` (multi-layer perceptron) applies `tanh` after every layer
except the last.

## Initialisation, deterministically

If every weight starts at 0, every hidden unit computes the same thing and receives the same
gradient forever: random weights break the symmetry. Their *scale* matters too: too large and
`tanh` saturates at ±1 (gradient ≈ 0); too small and the signal fades. Glorot (Xavier)
initialisation draws from `uniform(-a, a)` with `a = sqrt(6 / (inputs + outputs))`, which keeps
activations at a sensible scale for `tanh`.

Tests must be reproducible, so the randomness comes from a seeded generator in the crate
(`rng.rs`, given), never from the OS: same seed, same weights, same training run, on every
machine. Draw the weights in row-major order so `Linear::new` and the test agree.

## The loss

Mean squared error compares predictions with targets:

```rust,ignore
pub fn mse(pred: &Var, target: &Var) -> Var {
    let d = pred - target;
    (&d * &d).mean()
}
```

`&d * &d` uses `d` twice: the graph gets two edges from `d`, and accumulation in `backward`
correctly gives `2d`. No special square operation needed.

## Gradient descent

The gradient points uphill, so step the other way, scaled by a *learning rate*:

```text
p ← p - lr · ∂L/∂p          for every parameter p
```

That's `Sgd::step`. The tensors are immutable, so "updating" a parameter means computing a new
tensor and storing it with `set_data` into the same node; every handle to the parameter (the
model's and the optimizer's) sees the new value, because they share the node.

The training loop, which the test runs:

```rust,ignore
let model = Mlp::new(&[2, 8, 1], &mut Rng::new(42));
let opt = Sgd::new(model.parameters(), 0.2);
for _ in 0..500 {
    opt.zero_grad();                         // leaves accumulate: clear first
    let loss = mse(&model.forward(&x), &y);  // forward pass: builds a fresh graph
    loss.backward();                         // backward pass: fills in the gradients
    opt.step();                              // update the parameters
}
```

Each iteration builds a new graph; the old one is freed when `loss` goes out of scope, because
nothing else holds its intermediate nodes. Only the parameters (owned by the model) survive.

## A seeded generator in a dozen lines

```rust
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn main() {
    let mut rng = SplitMix64(42);
    let unit = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64; // in [0, 1)
    println!("{unit}");
}
```

`wrapping_add` and `wrapping_mul` make the intended overflow explicit; plain `+` would panic in
a debug build.

## Traps

- Forgetting `zero_grad` doesn't crash: gradients just keep growing, and training diverges.
- `parameters()` must return **handles** (clones of the `Var`s), not copies of the data, or the
  optimizer updates tensors the model never reads.
- A learning rate too large makes the loss bounce or explode; too small and 500 steps aren't
  enough. The test's settings are known to work with the specified initialisation.

## See also

- [Understanding the difficulty of training deep feedforward neural networks](https://proceedings.mlr.press/v9/glorot10a/glorot10a.pdf) (Glorot & Bengio): where the initialisation comes from
- [CS231n: neural networks, part 2](https://cs231n.github.io/neural-networks-2/) on initialisation and losses
- [`u64::wrapping_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.wrapping_mul) and the [SplitMix64 reference](https://prng.di.unimi.it/splitmix64.c)
- [PyTorch: `torch.nn.Linear`](https://pytorch.org/docs/stable/generated/torch.nn.Linear.html) and [`torch.optim.SGD`](https://pytorch.org/docs/stable/generated/torch.optim.SGD.html), the grown-up versions
