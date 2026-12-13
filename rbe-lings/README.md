# rbe-lings

A terminal course through [Rust by Example](https://doc.rust-lang.org/rust-by-example/) (RBE):
read every page of the book in the terminal, and after each one, solve a small exercise on it
before moving on. Exercises use the [rustlings](https://github.com/rust-lang/rustlings) format,
so `rustlings dev check` can validate them.

## Setup

```sh
rustup default stable                # any toolchain >= 1.85 (edition 2024)
cargo install --path rbe-lings/tutor # installs the `rbe` tutor
rbe                                  # start (or resume) the course
```

`rbe` walks you through the whole book in order:

1. **Read**: the RBE page is rendered in the terminal. Scroll to the end, then `n` moves on.
2. **Try the exercise** that practises that page: `e` opens it in `$VISUAL`/`$EDITOR` (or edit it
   in another window; `rbe` notices the change).
3. **Submit** with `s`: `rbe` builds the exercise, runs its tests, runs clippy and runs the
   program, then shows the result. `n` unlocks only after it passes.

Other keys: `h` hint, `tab` switch between source and output, `r r` reset the exercise to its
original to retry it (your version is backed up to `.rbe-backup/`), `v` the reference solution
(after the exercise passes, or after 3 failed submits), `p` previous step, `t` contents (jump to any step
you have reached), `q` quit. Progress is saved in `.rbe-progress.toml` (git-ignored); `rbe reset`
starts over.

## Course outline

| Part | Chapters |
|------|----------|
| I · Rust by Example | 00 hello · 01 primitives · 02 custom types · 03 variable bindings · 04 types · 05 conversion · 06 flow control · 07 functions & closures · 08 modules · 09 crates & cargo · 10 attributes · 11 generics · 12 scoping (ownership, borrowing, lifetimes) · 13 traits · 14 `macro_rules!` · 15 error handling · 16 std types · 17 std misc · 18 testing · 19 unsafe · 20 compatibility & meta |
| II · Beyond the book | 21 smart pointers & concurrency · 22 unsafe & raw memory · 23 advanced traits & types · 24 async & proc macros |
| III · Capstone (`capstone/`) | `alloc` (arena and free-list allocators, `GlobalAlloc`) → `tensor` (strided tensors on that allocator) → `autograd` → `gpu` (CUDA backend via cudarc) |

Written so far: chapters 00–20 (the whole book: 197 pages, 166 exercises).

## Layout

```
course.toml         the course: every book page in order, each exercise after the page it practises
info.toml           exercise metadata and hints (rustlings format)
exercises/NN_topic  what the learner edits; README.md in each dir links the RBE pages
solutions/NN_topic  reference solutions, same file names
Cargo.toml          bin list, generated: don't edit by hand
tutor/              the `rbe` terminal tutor (ratatui)
```

## Adding exercises

For a batch (a new chapter): write the files as below, list them in `fragments/<dir>.toml`
(info.toml entries plus `after = "<book page>.md"`), check them with
`python3 tools/validate.py fragments/<dir>.toml` (works without touching the shared Cargo.toml),
then fold them in with `python3 tools/merge_fragments.py fragments/<dir>.toml` and delete the fragment.

For a single exercise:

1. Write `exercises/<dir>/<name>.rs`: a header comment saying what it practises and which RBE
   section it follows, at least one `// TODO` comment, and `#[cfg(test)]` tests unless it's a
   `test = false` exercise.
2. Write `solutions/<dir>/<name>.rs`, formatted with `rustfmt --edition 2024`.
3. Add an `[[exercises]]` entry to `info.toml` with a hint that ends in the RBE link, and a
   `{ exercise = "<name>" }` step in `course.toml` right after the page it practises.
4. Run `rbe verify` (every book page and exercise appears exactly once in `course.toml`), then
   `rustlings dev update` (regenerates `Cargo.toml`) and `rustlings dev check`. It checks
   that every exercise fails before it's solved and every solution passes
   `cargo clippy --profile test -- -D warnings`.
