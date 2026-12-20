# rbe-lings: learn Rust by Example in your terminal

An unofficial, hands-on course built on [Rust by Example](https://doc.rust-lang.org/rust-by-example/).
`rbe` is a terminal tutor that walks you through **every page of the book** in order, and after
each page gives you a small exercise on what you just read. You edit the file, submit it, and
`rbe` builds it, runs its tests, runs clippy and runs the program. You move on when it passes.
After the book come four chapters that go further, and a capstone where you build a small
deep-learning stack from scratch.

- **A "Start here" primer for Python programmers**: the quirks the book takes for granted
  (returning without `;`, `::` and `use`, what a macro is, `String` vs `&str`, `Option` instead of
  `None`), each next to its Python equivalent
- **197 book pages** rendered in the terminal, with syntax-highlighted examples
- **4 chapters beyond the book**, 36 lessons: smart pointers and concurrency, unsafe and raw
  memory (a `Vec` from scratch), advanced traits and types, async and procedural macros
- **A capstone in 22 milestones** and 26 lessons: allocators → a strided tensor library (views,
  broadcasting, a parallel matmul, a derive macro) → autograd that trains an MLP → CUDA kernels
  for your tensors
- **237 exercises**: fill in the code, fix the compile error, predict the value
- Hints that link to the page they're about; the reference solution unlocks after you pass (or get stuck)
- Your progress is saved; `r` resets an exercise so you can try it again

![Reading a page](rbe-lings/docs/screenshots/1-read.png)
![An exercise with its hint](rbe-lings/docs/screenshots/2-exercise-hint.png)
![A failed submit: the borrow checker explains](rbe-lings/docs/screenshots/3-submit-failed.png)
![A passing submit](rbe-lings/docs/screenshots/4-submit-passed.png)
![The contents](rbe-lings/docs/screenshots/5-contents.png)
![A lesson beyond the book: building a Vec](rbe-lings/docs/screenshots/6-lesson.png)
![A capstone milestone: a tiled CUDA matmul](rbe-lings/docs/screenshots/7-milestone.png)

## Getting started

You need [rustup](https://www.rust-lang.org/tools/install). The course pins its Rust version
(1.90.0, in `rbe-lings/rust-toolchain.toml`), and rustup installs it the first time you run cargo there.

```sh
git clone https://github.com/adishourya/rbe-lings
cd rbe-lings/rbe-lings
cargo install --path tutor   # installs the `rbe` command
rbe                          # start, or pick up where you left off
```

| Key | |
|-----|---|
| `↑↓` `jk` `space` `b` `g` `G` | scroll |
| `n` / `p` | next / previous step (`n` needs the page read to the end once, or the exercise passed) |
| `e` | open the exercise in `$EDITOR` (or edit it in any editor; `rbe` notices) |
| `o` | next file of a multi-file milestone |
| `s` | submit: build, test, clippy, run |
| `h` | hint |
| `r` `r` | reset the exercise (your version is backed up to `.rbe-backup/`) |
| `v` | the reference solution (after passing, or after 3 failed submits) |
| `t` | contents: chapters collapse and expand, each with a time estimate; open any page or lesson to read ahead (exercises unlock in order) |

The last capstone part (CUDA kernels) needs an NVIDIA GPU, its driver, and NVRTC; see
[rbe-lings/capstone/gpu/README.md](rbe-lings/capstone/gpu/README.md). Everything else only
needs Rust.

More, including how the course is laid out and how to add exercises and milestones:
[rbe-lings/README.md](rbe-lings/README.md).

The book itself is unchanged and lives in `src/`; this repository is a fork of
[rust-lang/rust-by-example](https://github.com/rust-lang/rust-by-example) and is not affiliated
with the Rust project. Like the book, everything here is dual-licensed under MIT and Apache 2.0.
The original README of Rust by Example follows.

---

# Rust By Example

[![Build Status](https://github.com/rust-lang/rust-by-example/actions/workflows/rbe.yml/badge.svg)](https://github.com/rust-lang/rust-by-example/actions)

Learn Rust with examples (Live code editor included)

## Using

If you'd like to read Rust by Example, you can visit <https://doc.rust-lang.org/rust-by-example/>
to read it online.

If you'd like to read it locally, [install Rust], and then:

```bash
git clone https://github.com/rust-lang/rust-by-example
cd rust-by-example
cargo install mdbook
mdbook build
mdbook serve
```

[install Rust]: https://www.rust-lang.org/tools/install

To be able to run the examples, you must be connected to the internet; you can
read all content offline, however!

**The following warnings can be ignored safely.**

```text
 WARN The command `mdbook-gettext` for preprocessor `gettext` was not found, but is marked as optional.
```

### Using translated version

If there is a translated resource in `po/` directory, it can be specified through `MDBOOK_BOOK__LANGUAGE` like below:

```bash
git clone https://github.com/rust-lang/rust-by-example
cd rust-by-example
cargo install mdbook
MDBOOK_BOOK__LANGUAGE=ja mdbook build
MDBOOK_BOOK__LANGUAGE=ja mdbook serve
```

## Contributing

Please see the [CONTRIBUTING.md] file for more details.

[CONTRIBUTING.md]: https://github.com/rust-lang/rust-by-example/blob/master/CONTRIBUTING.md

## Translating

Please see the [TRANSLATING.md] file for more details.

[TRANSLATING.md]: https://github.com/rust-lang/rust-by-example/blob/master/TRANSLATING.md

### Translating guide for each languages

* Japanese/日本語: [TRANSLATING_JA.md]

[TRANSLATING_JA.md]: https://github.com/rust-lang/rust-by-example/blob/master/TRANSLATING_JA.md

* Chinese/中文: [TRANSLATING_ZH.md]

[TRANSLATING_ZH.md]: https://github.com/rust-lang/rust-by-example/blob/master/TRANSLATING_ZH.md

## Translations to other languages

* [Bulgarian](https://github.com/kberov/rust-by-example-bg)
* [French](https://github.com/Songbird0/FR_RBE)
* [Russian](https://github.com/ruRust/rust-by-example)
* [Vietnamese](https://github.com/EyesCrypto-Insights/rust-by-example-vn)
* [Portuguese](https://github.com/nazarepiedady/rust-com-exemplos)

## License

Rust by Example is licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in Rust by Example by you, as defined in the Apache-2.0 license, shall be
dually licensed as above, without any additional terms or conditions.
