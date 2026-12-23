# Writing your own macro

Since chapter 1 you've used things with a `!`. Time to see behind it. A function can't have a
changing number of parameters, or make a new `struct`. A **macro** can, since it doesn't work with
values but with *code*, before it's compiled:

```rust
macro_rules! largest {
    ($only:expr) => {
        $only
    };
    ($first:expr, $($rest:expr),+) => {{
        let a = $first;
        let b = largest!($($rest),+);
        if a > b { a } else { b }
    }};
}

fn main() {
    println!("{}", largest!(3));
    println!("{}", largest!(3, 9, 4)); // 9
}
```

It reads like a `match`, but on code. The left side is a pattern, the right side what's put there
instead.

- `$first:expr`: any expression, called `$first`. Other kinds are `ident` (a name), `ty` (a type),
  `literal` and `block`.
- `$( ... ),+`: this part once or more, with commas between. With `*` it's none or more.
- On the right, `$($rest),+` writes it out again as many times as there were.
- The doubled `{{ }}`: the outer pair belongs to the macro, the inner one makes a block.

Here's a small `vec!`:

```rust
macro_rules! list {
    ($($item:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut v = Vec::new();
        $(v.push($item);)*
        v
    }};
}

fn main() {
    println!("{:?}", list![1, 2, 3]);
}
```

**Take a function if a function can do it.** Macros are harder to read, and their errors harder to
understand. They're good for repeating code that a function can't express, like the same `impl` for
ten types.

> **Curious?** And `#[derive(Debug)]`? That's a macro too, but of a second kind: a program that
> reads your struct and writes code. It's in the chapter on async and procedural macros, further
> on.

## The usual mistake in C

```c,wrong,quiet
#define DOUBLE(x) x + x
#define SWAP(a, b) t = a; a = b; b = t

int main(void) {
    printf("%d\n", 10 * DOUBLE(3)); // 10 * 3 + 3 = 33, not 60
    int s = 1, u = 2, t = 0;
    if (s > u)
        SWAP(s, u);                 // only the first part belongs to the if
    printf("%d %d\n", s, u);        // should still be 1 2, but is 2 0
}
# #include <stdio.h>
```

In C, a macro pastes *text*. So `10 *` applies only to the first `x`, and the `if` only to
`t = s;`. The values are mixed up although `s > u` is false. In Rust, `$x` is a whole expression,
the macro's result as well, and variables inside a macro can't clash with yours.
