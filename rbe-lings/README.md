# rbe-lings

A terminal course in Rust: read a short page, then solve an exercise on it before moving on. It
started as [Rust by Example](https://doc.rust-lang.org/rust-by-example/) (RBE) with exercises. Now it
has an order of its own, in which **nothing is used before it's taught**.

- **Chapters 1 to 16** teach Rust from the first line to threads, macros, C and async. They assume some
  Python, and a little C helps. Every chapter ends with an exercise that mixes it with the earlier ones.
  Coloured boxes answer the question you probably have ("Curious?") and tell how people got hurt elsewhere
  ("Footgun").
- **The usual mistake in C**: 50 small C programs, written the way people commonly write them. All of them
  compile, and all go wrong. `tools/check_pages.py` runs each one, so what the pages say about them really
  happens.
- **Chapters 17 to 20** go deeper: smart pointers, raw memory, advanced traits, async and procedural macros.
- **The capstones**: an allocator, a tensor library, autograd, multi-threaded code and GPU kernels. It all
  runs on any computer; only an optional last chapter needs an NVIDIA GPU.
- **Set aside**: the pages of RBE by topic, with our notes and exercises, are in `appendix/`. They aren't part of
  the course at the moment; [appendix/README.md](appendix/README.md) says how to put them back.

After a change to the chapters:

```sh
rbe verify                                      # every page and exercise is in course.toml, once
python3 tools/check_order.py                    # nothing is used before it's taught
python3 tools/check_headers.py                  # every header says what's wanted, and what the program prints
python3 tools/check_pages.py                    # the Rust examples work, and the C ones go wrong (needs gcc)
cd tutor && cargo test -- --ignored every_exercise   # every start fails, every solution passes
```

## Setup

```sh
cd rbe-lings                 # rust-toolchain.toml here pins Rust 1.90.0; rustup installs it
cargo install --path tutor   # installs the `rbe` tutor
rbe                          # start (or resume) the course
```

Run `rbe` from this directory, where the pinned toolchain applies: the checks it runs use that
toolchain, so the exercises behave the same on every machine.

`rbe` walks you through the course in order:

1. **Read** the page. Scroll to the end, then `n` moves on.
2. **Try the exercise** that practises that page: `e` opens it in `$VISUAL`/`$EDITOR` (or edit it
   in another window; `rbe` notices the change). In Helix, run `:workspace-trust` once: it loads
   `.helix/languages.toml`, which makes rust-analyzer check only the exercise you save, not all of them.
3. **Submit** with `s`: `rbe` builds the exercise, runs its tests, runs clippy and runs the
   program, then shows the result. `n` unlocks only after it passes, and you see how long it
   took, how many submits failed, and what you earned.

Capstone milestones work the same way, except that a milestone spans one or more source files
of a crate in `capstone/` (`o` cycles through them) and submitting runs the milestone's test
file.

Other keys: `h` hint, `tab` switch between source and output, `r r` reset the exercise to its
original to retry it (your version is backed up in your save), `v` the reference solution
(after the exercise passes, or after 3 failed submits), `p` previous step, `t` contents, `m` or `esc` menu,
`q` quit (it asks first, and tells you what's close; `q` again leaves). A page you've read before doesn't need scrolling to the end again: `n` moves on straight away.

The contents list every chapter collapsed except the one you're in: `enter` (or `→`/`l`) expands
a chapter, `←`/`h` collapses it, `g`/`G` jump to the top and bottom. Each chapter and step shows a
rough time estimate, and the header shows the time left in this step, this chapter and the course.
Estimates come from the size of each page (about 180 words or 6 lines of code a minute) and each
exercise; they're guides, not targets.

Reading is open: from the contents you can open any lesson, in any chapter, to read
ahead. Exercises and milestones unlock in order, as you pass the ones before them; `n` from a
page you're reading ahead skips over locked ones. When a page you've read changes in an
update, it's marked NEW and unread again; nothing locks because of it.

## Saves

`rbe` opens on a menu with three saves. Each has its own solutions, progress and stats. Opening an
empty one starts the course from the beginning, with the original exercises; the one you had open
is saved first. `x` twice on a save empties it (the old one is moved to `.rbe-saves/deleted/`).

Everything is saved as you go, in `.rbe-saves/` and `.rbe-progress.toml`. Both stay on your
computer: git ignores them. The exercise files you edit are ordinary files that git does track,
so leave them out if you commit.

### The same saves on several computers

Make an empty **private** repository, for example `gh repo create rbe-saves --private`. Then run this
once on every computer, in this directory:

```sh
rbe sync setup YOUR-NAME/rbe-saves
```

From then on `rbe` looks for newer work in the background when it starts, pushes each time an exercise
passes, and syncs once more when you quit. The menu has a **Sync** row that shows where you stand;
`enter` on it syncs now. If newer work arrives while you're in an exercise, your files stay as they
are until you choose Sync. Offline, everything works as usual and is sent later; the question before
leaving tells you if something isn't uploaded yet. `rbe sync` does it from the shell. git needs to be
able to push without asking for a password (`gh auth login`, then `gh auth setup-git`).

Steps done on either computer count. If you changed the same exercise on both, a solved version
wins over an unsolved one, otherwise the one on the computer that syncs last; the other version is kept in
`.rbe-saves/slotN/other-machine/`. Quit `rbe` on one computer before you go on at another, and
that won't come up.

## Stars, badges and practice

- **Stars**: 3 for passing with at most two failed submits, 2 with more, 1 after looking at the
  solution. Hints and time never cost a star. Compiler errors are how Rust talks to you.
- **Time** counts only while the exercise is open, and stops after 5 minutes without a key or a
  change to the file (15 while your editor is open in the same terminal).
- **XP and ranks** come from exercises and milestones, not from turning pages.
- **Practise again**: an exercise that took 3 or more failed submits, a hint or the solution comes
  back in the menu after 3 days, then after 7 and 21, as long as it stays hard.
- Days in a row are counted, and a missed day costs nothing.

Exercises solved before `rbe` kept stats say so, and have no time or stars until you do them again.

`RBE_PLAIN=1 rbe` turns off animation and uses your terminal's own colours.

## Course outline

| Part | Chapters |
|------|----------|
| I · Rust from the start | 1 values and printing · 2 functions, choices, loops · 3 several files · 4 ownership · 5 structs and methods · 6 enums, `match`, `Option` · 7 lists, text, maps · 8 errors · 9 tests, libraries, crates · 10 traits · 11 generics · 12 lifetimes · 13 closures and iterators · 14 `Box`, `dyn`, `Rc`, error types · 15 threads, files, programs · 16 macros, `unsafe`, C, async |
| II · Going deeper | 17 smart pointers & concurrency · 18 unsafe & raw memory · 19 advanced traits & types · 20 async & proc macros |
| III · Capstones (`capstone/`) | 21 `alloc` (arena and free-list allocators, `GlobalAlloc`) → 22 `tensor` (strided tensors on that allocator) → 23 `autograd` → 24 `parallel` (CPU threads, std only) → 25 `wgpu` (GPU kernels for any GPU, or none) → 26 `gpu` (optional: the same in CUDA) |

All of it is written: 173 pages, 185 exercises and 30 capstone milestones.

## Hardware

| Chapter | Runs on |
|---------|---------|
| 24 parallel programming | any CPU |
| 25 GPU kernels | NVIDIA, AMD, Intel, Apple and other GPUs, through Vulkan, Metal or Direct3D 12. Without a GPU, a software driver runs the kernels on the CPU. On Linux that may need a package: see [capstone/wgpu/README.md](capstone/wgpu/README.md) |
| 26 CUDA (optional) | NVIDIA GPUs only, with the driver and NVRTC: see [capstone/gpu/README.md](capstone/gpu/README.md) |

## Layout

```
course.toml         the course: every lesson in order, each exercise or milestone
                    after the page it practises
info.toml           exercise metadata and hints (rustlings format)
lessons/N_topic     our own pages (markdown). 1_values to 16_macros_unsafe are chapters 1 to 16;
                    21_... to 30_... belong to chapters 17 to 26
appendix/           the pages of RBE with our notes and exercises, set aside: not part of the course
exercises/N_topic   what the learner edits
solutions/N_topic   reference solutions, same file names
checks/N_topic      tests for exercises that come before tests are taught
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

1. Write `exercises/<dir>/<name>.rs`: a header that says what's wanted, with GOAL, DO, RULES and PRINTS
   (`python3 tools/check_headers.py --run` checks it), at least one `// TODO` comment, and
   `#[cfg(test)]` tests unless it's a `test = false` exercise.
2. Write `solutions/<dir>/<name>.rs`, formatted with `rustfmt --edition 2024`.
3. Add an `[[exercises]]` entry to `info.toml` with a hint, and a
   `{ exercise = "<name>" }` step in `course.toml` right after the page it practises.
4. Run `rbe verify` (every book page and exercise appears exactly once in `course.toml`), then
   `rustlings dev update` (regenerates `Cargo.toml`) and `rustlings dev check`. It checks
   that every exercise fails before it's solved and every solution passes
   `cargo clippy --profile test -- -D warnings`.

## Adding notes to a book page

This is for the pages of RBE, once the appendix is back in the course. Write `notes/<page>.md`, with the
same path as the page in `../src`. Whatever comes before the line `<!-- page -->` is shown above the book page, and the rest below it. Above: the idea in a few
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
