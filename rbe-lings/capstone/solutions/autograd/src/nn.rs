//! Milestone 4: layers, an optimizer, and a network that learns XOR.

use rbe_tensor::Tensor;

use crate::rng::Rng;
use crate::var::Var;

/// A fully connected layer: `y = x·W + b` for a batch `x` of shape `[batch, inputs]`.
pub struct Linear {
    /// `[inputs, outputs]`.
    pub weight: Var,
    /// `[outputs]`, broadcast over the batch.
    pub bias: Var,
}

impl Linear {
    /// Weights drawn uniformly from `[-a, a)` with `a = sqrt(6 / (inputs + outputs))` (Glorot /
    /// Xavier initialisation), in row-major order from `rng`; bias all zeros.
    ///
    /// Why not all zeros? Every hidden unit would then compute the same thing and receive the
    /// same gradient, forever: random weights break the symmetry. The scale keeps the variance
    /// of the activations roughly the same from layer to layer, so `tanh` doesn't saturate.
    pub fn new(inputs: usize, outputs: usize, rng: &mut Rng) -> Linear {
        let a = (6.0 / (inputs + outputs) as f64).sqrt();
        let w = (0..inputs * outputs).map(|_| rng.uniform(-a, a)).collect();
        Linear {
            weight: Var::new(Tensor::from_vec(w, &[inputs, outputs])),
            bias: Var::new(Tensor::zeros(&[outputs])),
        }
    }

    /// `x·W + b`, for `x` of shape `[batch, inputs]`; the result is `[batch, outputs]`.
    pub fn forward(&self, x: &Var) -> Var {
        &x.matmul(&self.weight) + &self.bias
    }

    /// `[weight, bias]`: handles to the parameters, so an optimizer can update them in place.
    pub fn parameters(&self) -> Vec<Var> {
        vec![self.weight.clone(), self.bias.clone()]
    }
}

/// A multi-layer perceptron: `Linear` layers with `tanh` between them (not after the last).
pub struct Mlp {
    pub layers: Vec<Linear>,
}

impl Mlp {
    /// `sizes = [2, 8, 1]` makes `Linear(2, 8)` then `Linear(8, 1)`, initialised in that order
    /// from `rng`. Panics if `sizes` has fewer than 2 entries.
    pub fn new(sizes: &[usize], rng: &mut Rng) -> Mlp {
        assert!(
            sizes.len() >= 2,
            "an Mlp needs at least an input and an output size"
        );
        let layers = sizes
            .windows(2)
            .map(|w| Linear::new(w[0], w[1], rng))
            .collect();
        Mlp { layers }
    }

    /// Runs `x` through every layer, applying `tanh` after each layer but the last.
    pub fn forward(&self, x: &Var) -> Var {
        let (last, hidden) = self.layers.split_last().expect("at least one layer");
        let h = hidden
            .iter()
            .fold(x.clone(), |h, layer| layer.forward(&h).tanh());
        last.forward(&h)
    }

    /// The parameters of every layer, in order.
    pub fn parameters(&self) -> Vec<Var> {
        self.layers.iter().flat_map(Linear::parameters).collect()
    }
}

/// Mean squared error: `mean((pred - target)²)`, a 0-d `Var`.
pub fn mse(pred: &Var, target: &Var) -> Var {
    let diff = pred - target;
    (&diff * &diff).mean()
}

/// Stochastic gradient descent: `p ← p − lr · ∂L/∂p` for every parameter.
pub struct Sgd {
    params: Vec<Var>,
    lr: f64,
}

impl Sgd {
    pub fn new(params: Vec<Var>, lr: f64) -> Sgd {
        Sgd { params, lr }
    }

    /// One update of every parameter that has a gradient (skip those that don't).
    pub fn step(&self) {
        for p in &self.params {
            if let Some(g) = p.grad() {
                p.set_data(&p.data() - &(&g * self.lr));
            }
        }
    }

    /// Clears every parameter's gradient. Call it before each `backward()`: gradients of leaves
    /// accumulate.
    pub fn zero_grad(&self) {
        for p in &self.params {
            p.zero_grad();
        }
    }
}
