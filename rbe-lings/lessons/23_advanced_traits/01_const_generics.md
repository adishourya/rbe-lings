# Const generics

Generics so far were over *types* (`Vec<T>`) and *lifetimes* (`Ref<'a, T>`). Rust also lets a
type or function be generic over a *value*, as long as that value is known at compile time.
These are **const generics**, and you've been using one all along: the `N` in the array type
`[T; N]`.

```rust
// `N` is a compile-time parameter of type `usize`. Each N gives a different function.
fn sum<const N: usize>(xs: [i32; N]) -> i32 {
    xs.iter().sum()
}

fn main() {
    println!("{}", sum([1, 2, 3]));       // N = 3, inferred from the argument
    println!("{}", sum::<2>([10, 20]));   // N = 2, written out with the turbofish
}
```

A const parameter is declared with `const NAME: Type`. Today `Type` can be any integer type,
`bool` or `char`. Inside the item, `N` is an ordinary constant expression: you can use it as a
value (`for i in 0..N`), in array lengths (`[T; N]`), and pass it on to other const generics.

## Types indexed by numbers

The real payoff is putting the number in a *type*, so the compiler checks it for you. A matrix
whose shape is part of its type:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix<const R: usize, const C: usize> {
    data: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn transpose(&self) -> Matrix<C, R> {
        let mut data = [[0; R]; C];
        for i in 0..R {
            for j in 0..C {
                data[j][i] = self.data[i][j];
            }
        }
        Matrix { data }
    }
}

fn main() {
    let m = Matrix { data: [[1, 2, 3], [4, 5, 6]] }; // Matrix<2, 3>
    let t: Matrix<3, 2> = m.transpose();
    println!("{:?}", t.data);
}
```

`transpose` turns a `Matrix<R, C>` into a `Matrix<C, R>`, and the signature says so. Matrix
multiplication is the classic example: an `R × K` matrix times a `K × C` matrix gives `R × C`, and
*only* when the inner dimensions agree. Write that in the signature and a mismatched product is
a type error, not a runtime panic:

```rust,ignore
impl<const R: usize, const K: usize> Matrix<R, K> {
    fn mul<const C: usize>(&self, other: &Matrix<K, C>) -> Matrix<R, C> { /* ... */ }
}
// Matrix<2, 3> * Matrix<3, 4>  -> Matrix<2, 4>    ok
// Matrix<2, 3> * Matrix<2, 3>  -> error[E0308]: expected `Matrix<3, _>`, found `Matrix<2, 3>`
```

The same trick works for anything with a fixed size: fixed-capacity buffers
(`ArrayVec<T, CAP>`), vectors in N dimensions (`Vector<3>`), units, ring buffers. There is no
runtime cost: `Matrix<2, 3>` is just six `i32`s, and the loops have constant bounds the
optimiser can unroll.

## Inference and the turbofish

The compiler infers const arguments from types, like it does for type parameters. When nothing
pins them down you write them out: `Matrix::<2, 2>::identity()`, or `sum::<4>(...)`. A const
argument that is more than a literal or a single name must be in braces: `foo::<{ N + 1 }>()`.

## Traps

- **No arithmetic on generic parameters in types (on stable).** `fn push(self) -> Stack<{ N + 1 }>`
  is rejected: "generic parameters may not be used in const operations". The feature for that
  (`generic_const_exprs`) is nightly-only. Design APIs so the output size is *another*
  parameter, as `mul` does with `C`.
- **`[T; N]` needs `T: Copy` (or a `const` value) for `[x; N]`.** For non-`Copy` elements use
  `std::array::from_fn(|i| ...)`, which builds an array of any length from a closure.
- **Defaults** are allowed (`struct Buf<const N: usize = 16>`) but, as with type defaults, they
  only apply when the type is *named*, not to inference.
- **Monomorphisation.** Each distinct `N` is a separate copy of the code. Generic over `N` for a
  handful of sizes is fine; for a size only known at run time, use a `Vec`.

## `array::from_fn`

`from_fn` is the tool that makes const-generic code pleasant, because you rarely have a value
you can copy N times:

```rust
fn squares<const N: usize>() -> [u64; N] {
    std::array::from_fn(|i| (i as u64) * (i as u64))
}

fn main() {
    let s: [u64; 5] = squares();
    assert_eq!(s, [0, 1, 4, 9, 16]);
    println!("{s:?}");
}
```

Notice that the caller picked `N` purely through the annotation `[u64; 5]`.

### See also

- The Reference: [Const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)
- [`std::array::from_fn`](https://doc.rust-lang.org/std/array/fn.from_fn.html)
- The const generics MVP announcement: <https://blog.rust-lang.org/2021/02/26/const-generics-mvp-beta.html>
