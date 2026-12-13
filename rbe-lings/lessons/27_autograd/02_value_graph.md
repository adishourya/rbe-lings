# Building the graph: `Rc<RefCell<Node>>`

In milestone 1 every arithmetic operation on `Value`s records a node. Writing

```rust,ignore
let a = Value::new(2.0);
let b = Value::new(-3.0);
let c = &a * &b;
let l = &c + &a;
```

computes `l.data() == -4.0` and also leaves behind the graph from the last lesson, ready for
`backward()`.

## Why shared ownership

`a` is an input of both `c` and `l`. Each node must keep its inputs alive (the backward pass
needs them later), and the user also keeps a handle to `a` to read `a.grad()` at the end. So a
node has *several owners* and no single one of them outlives the others: that is exactly what
`Rc` is for. Cloning an `Rc` makes another handle to the same allocation and bumps a counter;
the node is freed when the last handle goes.

And nodes must be **mutated** after they're shared: `backward()` writes gradients into nodes
that many `Rc`s point at, and an optimizer updates `data`. `Rc` only hands out `&T`, so the node
goes in a `RefCell`, which checks the borrow rules at runtime instead:

```rust,ignore
pub(crate) struct Node {
    pub(crate) data: f64,
    pub(crate) grad: f64,
    pub(crate) op: &'static str,
    pub(crate) parents: Vec<(Value, f64)>, // each input, with ∂self/∂input
}

#[derive(Clone)]
pub struct Value(pub(crate) Rc<RefCell<Node>>);
```

`Value` is a *newtype* around the `Rc`: users see a clean type with methods; `#[derive(Clone)]`
clones the handle, never the node. The fields are `pub(crate)` so `backward.rs` can reach them.

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
struct Value(Rc<RefCell<f64>>);

fn main() {
    let a = Value(Rc::new(RefCell::new(1.0)));
    let b = a.clone();                    // a second handle, same node
    *b.0.borrow_mut() += 41.0;
    println!("{}", *a.0.borrow());        // 42
    println!("{}", Rc::strong_count(&a.0)); // 2
    println!("{}", Rc::ptr_eq(&a.0, &b.0)); // true: identity, not equality
}
```

## Local derivatives, computed eagerly

Each operation computes its result *and* its local derivatives at once, while both inputs are at
hand, and stores the derivatives next to the parents:

```rust,ignore
impl Mul for &Value {
    type Output = Value;
    fn mul(self, rhs: &Value) -> Value {
        let (a, b) = (self.data(), rhs.data());
        Value::from_op(a * b, "*", vec![(self.clone(), b), (rhs.clone(), a)])
    }
}
```

The table you need:

```text
op        result      ∂/∂left    ∂/∂right
a + b     a + b       1          1
a - b     a - b       1          -1
a * b     a * b       b          a
a / b     a / b       1/b        -a/b²
-a        -a          -1
a.powf(p) aᵖ          p·aᵖ⁻¹
a.exp()   eᵃ          eᵃ
a.tanh()  t = tanh a  1 - t²
a.relu()  max(a, 0)   1 if a > 0, else 0
```

Storing numbers (not closures) works because every scalar operation's local derivative is one
number. For tensors (milestone 3) it won't be, and closures come in.

`powf`, `exp` and friends take `&self`: the node keeps `self.clone()` as its parent, and the
caller keeps their own handle.

## Operators: implement once, forward the rest

The real work is in `impl Add for &Value` (i.e. `Add<&Value> for &Value`) and its siblings. The
starting code adds, with a macro, the impls for owned `Value`s and for `f64` on either side, all
forwarding to yours; so `2.0 * &a + 1.0` works too, with each `f64` becoming a fresh leaf.

## Traps

- **`borrow()` guards live until the end of the statement.** `self.0.borrow().data` copies the
  `f64` out and drops the guard; returning a `Ref` from `data()` would leak a borrow to callers.
- `a * a` has the same node as both parents. That's fine: two entries in `parents`, both
  handles to `a`. Don't try to deduplicate.
- **Identity vs. equality**: two `Value::new(1.0)` are different nodes. Compare handles with
  `Rc::ptr_eq`, never by data.
- `Rc` cycles leak memory. This graph can't have cycles: a node only points to nodes that
  existed before it.

## See also

- The Book: [`Rc<T>`](https://doc.rust-lang.org/book/ch15-04-rc.html) and [`RefCell<T>`](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- [`Rc::ptr_eq`](https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq)
- [The newtype pattern](https://doc.rust-lang.org/rust-by-example/generics/new_types.html) in Rust by Example
- [micrograd's `engine.py`](https://github.com/karpathy/micrograd/blob/master/micrograd/engine.py): the same thing in Python, with closures
