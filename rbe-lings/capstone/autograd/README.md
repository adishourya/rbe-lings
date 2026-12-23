# rbe-autograd

Part 3 of the capstone (chapter 23 in the tutor): reverse-mode automatic differentiation, first
on scalars, then on `rbe-tensor` tensors, ending with a small MLP trained to compute XOR.

| milestone | you edit | test |
|-----------|----------|------|
| `autograd_m1` a scalar `Value` graph | `src/value.rs` | `tests/m1_value.rs` |
| `autograd_m2` `backward()` | `src/backward.rs` | `tests/m2_backward.rs` |
| `autograd_m3` tensor `Var`s | `src/var.rs` | `tests/m3_tensor_grad.rs` |
| `autograd_m4` `Linear`, `Mlp`, `Sgd`, XOR | `src/nn.rs` | `tests/m4_mlp.rs` |

`src/rng.rs` (a seeded SplitMix64 generator) is given. Milestones 3 and 4 use your finished
`rbe-tensor` (part 2). Gradients are checked against finite differences.

Submit a milestone in `rbe`, or run its test yourself from `capstone/`:

```sh
cargo test -p rbe-autograd --test m1_value
cargo test -p rbe-autograd --test m4_mlp -- --nocapture    # watch the loss fall
```

Reference solutions are in `../solutions/autograd`.
