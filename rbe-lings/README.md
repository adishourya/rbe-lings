# rbe-lings

A terminal course through [Rust by Example](https://doc.rust-lang.org/rust-by-example/) (RBE):
read every page of the book in the terminal, and after each one, solve a small exercise on it
before moving on. Then four chapters beyond the book, and a capstone where you build an allocator,
a tensor library, autograd, multi-threaded code and GPU kernels from scratch. It all runs on any
computer; only an optional last chapter needs an NVIDIA GPU. Exercises use the [rustlings](https://github.com/rust-lang/rustlings) format,
so `rustlings dev check` can validate them.

## Setup

```sh
cd rbe-lings                 # rust-toolchain.toml here pins Rust 1.90.0; rustup installs it
cargo install --path tutor   # installs the `rbe` tutor
rbe                          # start (or resume) the course
```

Run `rbe` from this directory, where the pinned toolchain applies: the checks it runs use that
toolchain, so the exercises behave the same on every machine.

`rbe` walks you through the course in order:

1. **Read**: the RBE page (or, from chapter 21 on, a lesson of this course) is rendered in the
   terminal. Pages that introduce a new idea come with our own notes: the idea in plain words before
   the page, and after it when to use it (a struct or an enum?), how C does it, and why Rust's
   authors chose something else. Scroll to the end, then `n` moves on.
2. **Try the exercise** that practises that page: `e` opens it in `$VISUAL`/`$EDITOR` (or edit it
   in another window; `rbe` notices the change).
3. **Submit** with `s`: `rbe` builds the exercise, runs its tests, runs clippy and runs the
   program, then shows the result. `n` unlocks only after it passes.

Capstone milestones work the same way, except that a milestone spans one or more source files
of a crate in `capstone/` (`o` cycles through them) and submitting runs the milestone's test
file.

Other keys: `h` hint, `tab` switch between source and output, `r r` reset the exercise to its
original to retry it (your version is backed up to `.rbe-backup/`), `v` the reference solution
(after the exercise passes, or after 3 failed submits), `p` previous step, `t` contents, `q` quit. A page you've read
before doesn't need scrolling to the end again: `n` moves on straight away.

The contents list every chapter collapsed except the one you're in: `enter` (or `→`/`l`) expands
a chapter, `←`/`h` collapses it, `g`/`G` jump to the top and bottom. Each chapter and step shows a
rough time estimate, and the header shows the time left in this step, this chapter and the course.
Estimates come from the size of each page (about 180 words or 6 lines of code a minute) and each
exercise; they're guides, not targets.

Reading is open: from the contents you can open any book page or lesson, in any chapter, to read
ahead. Exercises and milestones unlock in order, as you pass the ones before them; `n` from a
page you're reading ahead skips over locked ones. Progress is saved in `.rbe-progress.toml` (git-ignored); `rbe reset`
starts over.

## Course outline

| Part | Chapters |
|------|----------|
| Start here (optional) | Rust for Python programmers: the quirks the book takes for granted (expressions and `;`, loops, `::` and `use`, macros, `String` vs `&str`, traits, `Option`/`Result`, ownership), each next to its Python equivalent |
| I · Rust by Example | 00 hello · 01 primitives · 02 custom types · 03 variable bindings · 04 types · 05 conversion · 06 flow control · 07 functions & closures · 08 modules · 09 crates & cargo · 10 attributes · 11 generics · 12 scoping (ownership, borrowing, lifetimes) · 13 traits · 14 `macro_rules!` · 15 error handling · 16 std types · 17 std misc · 18 testing · 19 unsafe · 20 compatibility & meta |
| II · Beyond the book | 21 smart pointers & concurrency · 22 unsafe & raw memory · 23 advanced traits & types · 24 async & proc macros |
| III · Capstone (`capstone/`) | `alloc` (arena and free-list allocators, `GlobalAlloc`) → `tensor` (strided tensors on that allocator) → `autograd` → `parallel` (CPU threads, std only) → `wgpu` (GPU kernels for any GPU, or none) → `gpu` (optional: the same in CUDA) |

All of it is written: 197 book pages (77 with notes) and 84 lessons, 238 exercises and 30 capstone milestones.

## Hardware

| Chapter | Runs on |
|---------|---------|
| 28 parallel programming | any CPU |
| 29 GPU kernels | NVIDIA, AMD, Intel, Apple and other GPUs, through Vulkan, Metal or Direct3D 12. Without a GPU, a software driver runs the kernels on the CPU. On Linux that may need a package: see [capstone/wgpu/README.md](capstone/wgpu/README.md) |
| 30 CUDA (optional) | NVIDIA GPUs only, with the driver and NVRTC: see [capstone/gpu/README.md](capstone/gpu/README.md) |

## Layout

```
course.toml         the course: every book page and lesson in order, each exercise or milestone
                    after the page it practises
info.toml           exercise metadata and hints (rustlings format)
lessons/NN_topic    our own reading pages for the primer and chapters 21-30 (markdown)
notes/              our notes on book pages, same paths as in the book's src/
exercises/NN_topic  what the learner edits; README.md in each dir links the pages
solutions/NN_topic  reference solutions, same file names
Cargo.toml          bin list, generated: don't edit by hand (its [dependencies] are kept)
capstone/           cargo workspace: alloc, tensor, tensor-derive, autograd, parallel, wgpu, gpu
  milestones/*.toml one file per part: each milestone's crate, test file, files, lessons, hint
  solutions/        reference versions of every file a milestone edits
tools/              validate and merge new exercises, lessons and milestones
tutor/              the `rbe` terminal tutor (ratatui)
```

## Adding exercises

For a batch (a new chapter): write the files as below, list them in `fragments/<dir>.toml`
(info.toml entries plus `after = "<book page>.md"` or `after = "lessons/<dir>/NN_x.md"`; a
fragment with a top-level `title` becomes a new chapter of lessons and exercises), check them with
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

## Adding notes to a book page

Write `notes/<page>.md`, with the same path as the page in `../src`. Whatever comes before the line
`<!-- page -->` is shown above the book page, and the rest below it. Above: the idea in a few
sentences, without Rust the reader doesn't know yet. Below: when to use it, how C does it (and Python
where that helps), and why Rust differs. The book's own files stay as they are. `rbe verify` checks
that every note belongs to a page.

## Adding capstone milestones

Write the crate's starting files (compiling, with `todo!()` where the learner works), a test file
`capstone/<crate>/tests/mN_x.rs`, the finished files under `capstone/solutions/`, lessons, and an
entry in `capstone/milestones/<part>.toml`. Then:

```sh
python3 tools/validate_capstone.py capstone/milestones/<part>.toml   # start fails, solutions pass
python3 tools/add_capstone.py capstone/milestones/{alloc,tensor,autograd,parallel,wgpu,gpu}.toml
rbe verify
```

## Screenshots

`cargo test -- --ignored screenshots` in `tutor/` renders `docs/screenshots/*.svg` from the
tutor's real drawing buffer; the PNGs are made from those with headless Chromium.
