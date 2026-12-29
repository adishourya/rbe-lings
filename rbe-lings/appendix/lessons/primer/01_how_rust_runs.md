# How a Rust program runs

**The quirk:** there is no `python script.py`. Rust is compiled first, then run. Nothing runs
until the whole file is accepted by the compiler.

This chapter is a short bridge from Python to Rust. Rust by Example (RBE) sometimes uses an idea
a page or two before it explains it. These lessons name those ideas up front, next to the Python
you already know. They are optional: skip any you don't need.

## Compiled, not interpreted

Python reads your file and runs it line by line. A typo on line 50 only blows up when line 50
runs. Rust works in two steps:

1. `rustc` (the compiler) reads the **whole** program, checks every type, and writes a binary.
2. You run that binary. It no longer needs Rust at all.

So a mistake anywhere stops everything, even in code that would never run. That feels strict at
first. The upside: whole classes of bugs (wrong type, missing case, use of a freed value) never
reach run time.

## `fn main` is the entry point

```python
# Python: top-level code just runs.
print("hello")

if __name__ == "__main__":
    print("main guard")
```

```rust
// Rust: nothing runs at the top level. Execution starts in `main`.
fn main() {
    println!("hello");
}
```

Outside a function you may only *declare* things: functions, structs, `use` lines, constants.
A bare `println!` at the top level is a compile error.

## cargo is pip + venv + make

| Python | Rust |
| --- | --- |
| `pip install x` | add `x` to `Cargo.toml` |
| `python main.py` | `cargo run` |
| `pytest` | `cargo test` |
| `ruff` / `black` | `cargo clippy` / `cargo fmt` |

`cargo` reads `Cargo.toml` (like `pyproject.toml`), downloads dependencies, calls `rustc`, and
runs the result. In this course the tutor runs cargo for you, but the commands are the same.

## The error is the teacher

Rust's error messages are long because they are trying to help. Read them top to bottom:

```text
error[E0308]: mismatched types
 --> src/main.rs:2:18
  |
2 |     let n: i32 = "five";
  |            ---   ^^^^^^ expected `i32`, found `&str`
  |            |
  |            expected due to this
```

- `error[E0308]`: the error code. `rustc --explain E0308` prints a full explanation.
- `--> src/main.rs:2:18`: file, line, column.
- The `^^^` marks what is wrong; the `---` marks *why* the compiler expected something else.
- Often a `help:` line follows with the exact fix. It is usually right.

Fix the **first** error first. Later errors are often caused by the first one and vanish with it.

In Python you meet errors as a traceback at run time. In Rust you meet them before the program
starts. Same idea, earlier. Most exercises in this course begin as a compile error on purpose:
the message tells you what to do.

## Where the book covers this

- [Hello World](https://doc.rust-lang.org/rust-by-example/hello.html)
- [Cargo](https://doc.rust-lang.org/rust-by-example/cargo.html)
- [Error index](https://doc.rust-lang.org/error_codes/error-index.html): every `E0xxx` code explained
