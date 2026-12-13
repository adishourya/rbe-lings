# rbe-lings: learn Rust by Example in your terminal

An unofficial, hands-on course built on [Rust by Example](https://doc.rust-lang.org/rust-by-example/).
`rbe` is a terminal tutor that walks you through **every page of the book** in order, and after
each page gives you a small exercise on what you just read. You edit the file, submit it, and
`rbe` builds it, runs its tests, runs clippy and runs the program. You move on when it passes.

- **197 book pages** rendered in the terminal, with syntax-highlighted examples
- **166 exercises**: fill in the code, fix the compile error, predict the value
- Hints that link to the page they're about; the reference solution unlocks after you pass (or get stuck)
- Your progress is saved; `r` resets an exercise so you can try it again

![Reading a page](rbe-lings/docs/screenshots/1-read.png)
![An exercise with its hint](rbe-lings/docs/screenshots/2-exercise-hint.png)
![A failed submit: the borrow checker explains](rbe-lings/docs/screenshots/3-submit-failed.png)
![A passing submit](rbe-lings/docs/screenshots/4-submit-passed.png)
![The contents](rbe-lings/docs/screenshots/5-contents.png)

## Getting started

You need Rust 1.85 or newer ([install Rust](https://www.rust-lang.org/tools/install)).

```sh
git clone https://github.com/adishourya/rbe-lings
cd rbe-lings
cargo install --path rbe-lings/tutor   # installs the `rbe` command
cd rbe-lings && rbe                    # start, or pick up where you left off
```

| Key | |
|-----|---|
| `↑↓` `jk` `space` `b` `g` `G` | scroll |
| `n` / `p` | next / previous step (`n` needs the page read to the end, or the exercise passed) |
| `e` | open the exercise in `$EDITOR` (or edit it in any editor; `rbe` notices) |
| `s` | submit: build, test, clippy, run |
| `h` | hint |
| `r` `r` | reset the exercise (your version is backed up to `.rbe-backup/`) |
| `v` | the reference solution (after passing, or after 3 failed submits) |
| `t` | contents: jump to any step you've reached |

More, including how the course is laid out and how to add exercises:
[rbe-lings/README.md](rbe-lings/README.md). Chapters that go beyond the book (smart pointers,
unsafe and raw memory, advanced traits, async, proc macros) and a capstone project (an allocator,
then a tensor library with autograd and a GPU backend) are planned.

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
