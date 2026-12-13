# Arithmetic and broadcasting

Milestone 3 makes `&a + &b`, `&a * 2.0` and friends work, with NumPy's *broadcasting*: adding a
`[3]` row to every row of a `[2, 3]` matrix without writing a loop or copying the row.

## Operators on references

`a + b` is sugar for `Add::add(a, b)`, which takes both operands **by value**. For a `Copy` type
like `f64` that's free; for a tensor it would consume `a` and `b`, so after `let c = a + b;`
neither could be used again. The fix is to implement the trait for *references*:

```rust
use std::ops::Add;

#[derive(Debug)]
struct V(Vec<f64>);

impl Add<&V> for &V {
    type Output = V;
    fn add(self, rhs: &V) -> V {
        V(self.0.iter().zip(&rhs.0).map(|(x, y)| x + y).collect())
    }
}

fn main() {
    let a = V(vec![1.0, 2.0]);
    let b = V(vec![10.0, 20.0]);
    let c = &a + &b;          // a and b are only borrowed
    let d = &c + &a;          // ... so they can be used again
    println!("{d:?}");
}
```

`impl Add<&V> for &V` has an elided lifetime on each reference; it means "for any two borrows".
The result is a new, owned value. `ndarray`, `nalgebra` and our tensor all follow this pattern,
and add forwarding impls so owned operands work too (`a.clone() + b`): in `ops.rs` those are
given, and you write the two real impls inside a `macro_rules!` that stamps them out for `+`,
`-`, `*` and `/`. The operator arrives in the macro as a `$op:tt` token, so `x $op y` expands to
`x + y` and so on.

Scalars on the right are an impl of `Add<T> for &Tensor<T>`. Scalars on the *left*
(`2.0 * &a`) can't be written generically: `impl<T: Num> Mul<&Tensor<T>> for T` is rejected by
the orphan rule, because the self type `T` is an uncovered type parameter and someone else's
crate could own both `Mul` and the concrete `T`. So the starting code implements it once per
concrete type (`f32`, `f64`, `i32`, `i64`) with a macro, which is how the standard library
handles the same problem.

## Broadcasting rules

Two shapes are compatible when, **aligned from the right**, each pair of sizes is equal or one
of them is 1. Missing leading axes count as 1. The result takes the larger size of each pair:

```text
[2, 3]    +  [3]       ->  [2, 3]       the row is reused for every row
[2, 1]    *  [1, 3]    ->  [2, 3]       an outer product
[5, 1, 4] +  [3, 1]    ->  [5, 3, 4]
[2, 3]    +  [2]       ->  error        3 vs 2
```

## Broadcasting is a view with stride 0

How do you "repeat" the row `[10, 20, 30]` twice without copying it? Give the new axis
**stride 0**: stepping along it doesn't move in the buffer at all.

```text
row:              shape [3],    strides [1]
broadcast_to [2,3]: shape [2, 3], strides [0, 1]

element [i, j] = buffer[offset + 0 * i + 1 * j] = row[j]
```

The same goes for an existing axis of size 1: its stride becomes 0 and its size grows. So
`broadcast_to` is just another view, like the ones from milestone 2, and `zip_map` is short:
compute the common shape, `broadcast_to` both operands, walk them together.

```rust
fn main() {
    // [2, 1] column broadcast to [2, 3]: strides [1, 0]
    let col = [100, 200];
    let (shape, strides) = ([2, 3], [1, 0]);
    for i in 0..shape[0] {
        let row: Vec<i32> = (0..shape[1]).map(|j| col[i * strides[0] + j * strides[1]]).collect();
        println!("{row:?}"); // [100, 100, 100] then [200, 200, 200]
    }
}
```

A broadcast view is read-only in spirit: several logical elements share one memory slot.
Writing through it would change all of them. Our tensors are immutable, so this can't happen.

## Errors that say what went wrong

A mismatch is a programming error, like an out-of-bounds index, so these functions panic rather
than return `Result`. Make the message useful: both shapes, and the word the test looks for.

```text
shape mismatch: cannot broadcast [2, 3] with [2]
```

## Traps

- Align from the **right**. `[3]` broadcasts against `[2, 3]`, not against `[3, 2]`.
- `broadcast_to` can add leading axes and grow size-1 axes, but never drop an axis or shrink one:
  `[1, 3]` doesn't broadcast to `[3]`.
- Size 0 follows the same rules: `[0]` with `[1]` gives `[0]`, but `[0]` with `[2]` is an error.
- `map` and `zip_map` may produce a different element type (`Tensor<bool>` from a comparison),
  so give them their own type parameters instead of reusing `T`.

## See also

- [`std::ops`](https://doc.rust-lang.org/std/ops/index.html) and [operator overloading in Rust by Example](https://doc.rust-lang.org/rust-by-example/trait/ops.html)
- The Reference: [the orphan rule](https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules)
- [NumPy broadcasting](https://numpy.org/doc/stable/user/basics.broadcasting.html)
- [`macro_rules!`](https://doc.rust-lang.org/reference/macros-by-example.html) and the `tt` fragment
