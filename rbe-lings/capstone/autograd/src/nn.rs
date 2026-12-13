//! Milestone 4: layers, an optimizer, and a network that learns XOR.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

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
        // TODO: a = sqrt(6 / (inputs + outputs)); `inputs * outputs` draws of `rng.uniform(-a, a)`
        //       into a `[inputs, outputs]` tensor (row-major draw order matters: the test checks it);
        //       bias `Tensor::zeros(&[outputs])`.
        todo!()
    }

    /// `x·W + b`, for `x` of shape `[batch, inputs]`; the result is `[batch, outputs]`.
    pub fn forward(&self, x: &Var) -> Var {
        // TODO: `x.matmul(&W) + b` (the `+` broadcasts the bias over the batch).
        todo!()
    }

    /// `[weight, bias]`: handles to the parameters, so an optimizer can update them in place.
    pub fn parameters(&self) -> Vec<Var> {
        // TODO: `vec![weight.clone(), bias.clone()]`.
        todo!()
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
        // TODO: assert at least 2 sizes; one `Linear` per neighbouring pair (`windows(2)`).
        todo!()
    }

    /// Runs `x` through every layer, applying `tanh` after each layer but the last.
    pub fn forward(&self, x: &Var) -> Var {
        // TODO: `tanh()` after every layer except the last.
        todo!()
    }

    /// The parameters of every layer, in order.
    pub fn parameters(&self) -> Vec<Var> {
        // TODO: all layers' parameters, in order (`flat_map`).
        todo!()
    }
}

/// Mean squared error: `mean((pred - target)²)`, a 0-d `Var`.
pub fn mse(pred: &Var, target: &Var) -> Var {
    // TODO: `d = pred − target`, then `(d * d).mean()`.
    todo!()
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
        // TODO: for each parameter with a gradient: `set_data(data − lr · grad)`.
        todo!()
    }

    /// Clears every parameter's gradient. Call it before each `backward()`: gradients of leaves
    /// accumulate.
    pub fn zero_grad(&self) {
        // TODO: `zero_grad()` every parameter.
        todo!()
    }
}
