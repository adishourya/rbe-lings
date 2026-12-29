# Cheat sheet: Python → Rust

One page to come back to. Each line is Python, then Rust.

## Basics

| Python | Rust |
| --- | --- |
| `x = 5` | `let x = 5;` |
| `x = 5` (changes later) | `let mut x = 5;` |
| `x: int = 5` | `let x: i32 = 5;` |
| `# comment` | `// comment` |
| `"""docstring"""` | `/// doc comment` |
| `None` | `None` (only in an `Option`) |
| `True`, `and`, `or`, `not` | `true`, `&&`, `\|\|`, `!` |
| `x ** 2` | `x.pow(2)` or `x.powi(2)` |
| `7 // 2`, `7 % 2` | `7 / 2`, `7 % 2` (ints) |
| `int(s)` | `s.parse::<i32>()` |
| `str(n)` | `n.to_string()` |
| `float(n)` | `n as f64` |

## Functions and control flow

| Python | Rust |
| --- | --- |
| `def f(a: int) -> int:` | `fn f(a: i32) -> i32 {` |
| `return a * 2` | `a * 2` (last line, no `;`) |
| `a if c else b` | `if c { a } else { b }` |
| `elif` | `else if` |
| `for i in range(n):` | `for i in 0..n {` |
| `for i, x in enumerate(xs):` | `for (i, x) in xs.iter().enumerate() {` |
| `while True:` | `loop {` |
| `pass` | `{}` |
| `match x: case 1: ...` | `match x { 1 => ..., _ => ... }` |
| `lambda x: x + 1` | `\|x\| x + 1` |

## Strings

| Python | Rust |
| --- | --- |
| `f"{x} {y!r} {z:.2f}"` | `format!("{x} {y:?} {z:.2}")` |
| `print(x)` | `println!("{x}")` |
| `s + t` | `format!("{s}{t}")` or `s.push_str(&t)` |
| `len(s)` | `s.chars().count()` (`s.len()` is bytes) |
| `s.split(",")` | `s.split(',')` |
| `s.strip()` | `s.trim()` |
| `s.upper()` | `s.to_uppercase()` |
| `x in s` | `s.contains(x)` |

## Collections

| Python | Rust |
| --- | --- |
| `[1, 2, 3]` | `vec![1, 2, 3]` |
| `xs.append(x)` | `xs.push(x)` |
| `xs[-1]` | `xs[xs.len() - 1]` or `xs.last()` |
| `xs[1:3]` | `&xs[1..3]` |
| `len(xs)` | `xs.len()` |
| `[x * 2 for x in xs]` | `xs.iter().map(\|x\| x * 2).collect::<Vec<_>>()` |
| `{"a": 1}` | `HashMap::from([("a", 1)])` |
| `d[k] = v` | `d.insert(k, v);` |
| `d.get(k, 0)` | `d.get(&k).copied().unwrap_or(0)` |
| `(1, "a")` | `(1, "a")` |
| `set()` | `HashSet::new()` |

## Types, errors and modules

| Python | Rust |
| --- | --- |
| `class P:` | `struct P { ... }` + `impl P { ... }` |
| `def __init__` | `fn new(...) -> Self` (convention) |
| `__str__` / `__repr__` | `impl fmt::Display` / `#[derive(Debug)]` |
| `Protocol` / ABC | `trait` |
| `raise ValueError` | `return Err(...)` |
| `try: ... except:` | `match r { Ok(v) => ..., Err(e) => ... }` |
| (let it propagate) | `?` |
| uncaught `raise` | `panic!("...")` |
| `assert a == b` | `assert_eq!(a, b);` |
| `from a.b import c` | `use a::b::c;` |
| `import a` then `a.f()` | `use a;` then `a::f()` |
| `pip install x` | add `x` to `Cargo.toml` |

## The `!`, the `::`, the `&`

- `name!(...)`: a macro; call it like a function.
- `a::b`: a path through modules, types and enums. `a.b`: a field or method of a value.
- `&x`: lend `x` to read. `&mut x`: lend it to change. Plain `x`: give it away (a move).

## Where the book covers this

- [Rust by Example, contents](https://doc.rust-lang.org/rust-by-example/index.html)
- [`std` library docs](https://doc.rust-lang.org/std/index.html): search box at the top
