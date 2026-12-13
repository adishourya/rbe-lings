# Automatic differentiation

Training a neural network means: compute a *loss* (one number saying how wrong the network is),
then nudge every parameter in the direction that lowers it. That direction is the **gradient**,
the vector of partial derivatives ∂loss/∂parameter. A network has thousands to billions of
parameters, so you need all those derivatives cheaply and exactly. That is what *automatic
differentiation* (autodiff, autograd) does, and what you build in this part:

1. `autograd/src/value.rs`: a graph of scalar `Value`s, built by ordinary arithmetic.
2. `autograd/src/backward.rs`: `backward()`, which fills in every gradient in one pass.
3. `autograd/src/var.rs`: the same for tensors, on top of your `rbe-tensor`.
4. `autograd/src/nn.rs`: layers, an optimizer, and a tiny network that learns XOR.

## Three ways to get a derivative

- **Symbolic**: differentiate the formula like in school. Exact, but formulas blow up in size,
  and programs with loops and `if`s aren't formulas.
- **Numeric**: `(f(x + h) - f(x - h)) / 2h` for a small `h`. Easy, but approximate, and it needs
  two evaluations of `f` *per parameter*: hopeless for a million parameters. The tests use it,
  on small inputs, to check your exact gradients.
- **Automatic**: record the elementary operations the program actually performs (`+`, `*`,
  `tanh`, ...), each of which has a known derivative, and combine them with the chain rule.
  Exact, and works through any control flow, since only the operations executed are recorded.

## The chain rule on a graph

Take `L = (a * b) + a` with `a = 2`, `b = -3`. Name the intermediate `c = a * b`, so `L = c + a`.
Every operation knows its **local derivatives**: for `c = a * b`, ∂c/∂a = b and ∂c/∂b = a; for
`L = c + a`, both are 1.

```text
a ──┬──► c = a*b ──► L = c + a
b ──┘                  ▲
a ─────────────────────┘
```

The chain rule says a derivative along a path is the product of the local derivatives on it,
and when a variable reaches the output along several paths, the contributions **add up**:

```text
∂L/∂a = ∂L/∂c * ∂c/∂a  +  ∂L/∂a (direct)  = 1 * b + 1 = -2
∂L/∂b = ∂L/∂c * ∂c/∂b                     = 1 * a     =  2
```

## Forward mode and reverse mode

You can apply the chain rule from the inputs forward (carry ∂node/∂a along with every value) or
from the output backward (carry ∂L/∂node from L back to the inputs). Forward mode needs one pass
per *input*; reverse mode needs one pass per *output*. A loss is a single output with many
inputs, so deep learning uses **reverse mode**, better known as *backpropagation*:

1. Run the program normally (the *forward pass*), recording a graph of what was computed, with
   each node's local derivatives.
2. Set ∂L/∂L = 1 and walk the graph from the output back to the inputs (the *backward pass*);
   each node passes `its gradient × local derivative` to each of its inputs, which add up what
   they receive.

A node must have received *all* its contributions before it passes its own gradient on, so the
backward pass visits nodes in reverse **topological order**: milestone 2.

```rust
fn main() {
    // the example above, by hand: forward pass, then backward pass
    let (a, b) = (2.0, -3.0);
    let c = a * b;
    let l = c + a;
    let dl_dl = 1.0;
    let dl_dc = dl_dl * 1.0;
    let dl_da = dl_dc * b + dl_dl * 1.0; // two paths: add
    let dl_db = dl_dc * a;
    println!("L = {l}, dL/da = {dl_da}, dL/db = {dl_db}");
}
```

The cost of the backward pass is a small constant times the forward pass, however many
parameters there are. That one fact is why training large networks is possible at all.

## See also

- [Automatic differentiation in machine learning: a survey](https://arxiv.org/abs/1502.05767) (Baydin et al.), sections 2-3
- [micrograd](https://github.com/karpathy/micrograd) and its [video walkthrough](https://www.youtube.com/watch?v=VMj-3S1tku0) by Andrej Karpathy: milestones 1-2 follow it closely
- [Calculus on computational graphs: backpropagation](https://colah.github.io/posts/2015-08-Backprop/) by Christopher Olah
- [PyTorch: a gentle introduction to `torch.autograd`](https://pytorch.org/tutorials/beginner/blitz/autograd_tutorial.html)
