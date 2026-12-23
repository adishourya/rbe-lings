# Your own project with `cargo`

So far the course took care of the files. For a project of your own, `cargo` does. In a terminal:

```text
cargo new expenses
cd expenses
cargo run
```

`cargo new` makes a folder like this:

```text
expenses/
├── Cargo.toml      what the project is called, and what it needs
└── src/
    └── main.rs     your program
```

```text
[package]
name = "expenses"
version = "0.1.0"
edition = "2024"

[dependencies]
```

The commands you'll use:

- `cargo run` compiles and starts it. `cargo run -- march` passes `march` on to your program.
- `cargo check` only looks for errors. Quicker, so use it while you write.
- `cargo test` runs the tests.
- `cargo build --release` makes the fast version. This is the one where numbers wrap around instead
  of stopping (chapter 1), unless you set `overflow-checks = true`.
- `cargo fmt` lays out your code in the usual way, and `cargo clippy` gives good advice.

Try `cargo new` outside this course now, if you like. It's the best way to play around.

> **Curious?** What's an edition? Every few years Rust changes small things that would break old
> programs. Each project says which edition it's written for, and all of them go on working, even
> mixed together.

> **In C** there's no such tool that everybody uses. There's `make`, CMake, Meson and more, and
> each library comes with its own. In Python it's `pip`, `venv` and `pyproject.toml` together.
