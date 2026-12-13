# Gradients of tensor operations

Scalar `Value`s are perfect for learning and hopeless for speed: a network with a million
weights would be a million heap nodes. Real frameworks put a whole **tensor** in each node.
Milestone 3's `Var` is that: the same graph, topological order and backward pass, but each node
holds a `Tensor<f64>` and its gradient is a tensor of the same shape.

## Closures instead of numbers

For a scalar op, the local derivative was one number. For `y = relu(x)` with `x` of 1000
elements it would be a 1000 × 1000 Jacobian matrix, almost all zeros. Nobody builds it. The
backward pass only ever needs **gradient in, gradients out**: given ∂L/∂y, produce ∂L/∂x (a
*vector-Jacobian product*). So each node stores a closure that does exactly that:

```rust,ignore
type BackwardFn = Box<dyn Fn(&Tensor<f64>) -> Vec<Tensor<f64>>>;
```

- `dyn Fn` because every operation has its own closure type, and one `Vec<Var>` of parents must
  hold nodes made by any of them: a trait object erases the differences.
- `Box` because a trait object has no size known at compile time; it lives on the heap.
- The closure is `move`, so it **owns** what it needs from the forward pass (copies of the input
  data, a mask, a shape). Tensors share their buffers, so "copying" them is an `Arc` clone.

```rust
fn main() {
    // a backward closure for y = 3 * x, owning its constant
    let k = 3.0;
    let backward: Box<dyn Fn(&[f64]) -> Vec<f64>> =
        Box::new(move |g| g.iter().map(|gi| gi * k).collect());
    println!("{:?}", backward(&[1.0, 0.5])); // [3.0, 1.5]
}
```

## The gradients you need

With `g` = ∂L/∂(output):

```text
y = a + b        ∂a = g                ∂b = g
y = a - b        ∂a = g                ∂b = -g
y = a * b        ∂a = g * b            ∂b = g * a        (elementwise)
y = a.matmul(b)  ∂a = g.matmul(bᵀ)     ∂b = aᵀ.matmul(g)
y = relu(a)      ∂a = g * (a > 0)
y = tanh(a)      ∂a = g * (1 - y²)
y = a.sum()      ∂a = g broadcast to a's shape (every element gets the same)
y = a.mean()     ∂a = the same, divided by the number of elements
```

The matmul rule looks magic but you can derive it from shapes alone: `a` is `[m, k]`, `b` is
`[k, n]`, `g` is `[m, n]`. The only product of `g` and `b` with shape `[m, k]` is `g · bᵀ`, and
the only one of `a` and `g` with shape `[k, n]` is `aᵀ · g`. Your `t()` from the tensor part
is a free view, and your `matmul` handles non-contiguous operands.

## Broadcasting backwards: `unbroadcast`

`x + bias` with `x: [4, 3]` and `bias: [3]` broadcasts the bias over 4 rows: each bias element is
*used 4 times*. Uses add up in the chain rule, so its gradient is the sum of the 4 gradients:
`g.sum_axis(0)`. In general, the gradient for an operand is `g` summed back down to the
operand's shape:

1. sum away leading axes that broadcasting added (`[4, 3]` → `[3]`);
2. sum, keeping the axis, every axis where the operand had size 1 (`[4, 3]` → `[1, 3]` for an
   operand of shape `[1, 3]`).

That's `unbroadcast`, and `+`, `-`, `*` apply it to both sides. `keepdim` from milestone 4 of
the tensor part is exactly what step 2 needs.

## Accumulating tensors

`grad` is `Option<Tensor<f64>>`: `None` until some gradient arrives. When a parent receives a
gradient, take the old one out (`Option::take`) and put back `Some(old + new)`, or just `new`
if there was none. The same `+=` rule as for scalars, and the same reset of non-leaf gradients
at the start of `backward`.

The output must have a single element (a loss): ∂L/∂L is then a tensor of ones of that shape.

## Traps

- Each backward closure must return gradients **in the order of `parents`**, each with that
  parent's shape. A shape mismatch here shows up later as a confusing broadcasting panic.
- Capture what the closure needs *before* building the node, not by reaching back into the
  parents at backward time: by then an optimizer may have changed their data.
- relu isn't differentiable at exactly 0. Use 0 there (like everyone else); the tests avoid it.
- Borrow discipline as before: compute the parents' gradients while holding `node.0.borrow()`,
  then drop it before `borrow_mut()` on any parent.

## See also

- [Trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) and [closures](https://doc.rust-lang.org/book/ch13-01-closures.html) in the Book
- The Reference: [closure types and capture modes](https://doc.rust-lang.org/reference/types/closure.html)
- [`Option::take`](https://doc.rust-lang.org/std/option/enum.Option.html#method.take)
- [CS231n notes on backprop](https://cs231n.github.io/optimization-2/), including gradients for vectorised operations
