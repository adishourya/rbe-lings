# Using other people's crates

https://crates.io has more than a hundred thousand libraries. To use one, for example `rand` for
random numbers:

```text
cargo add rand
```

That adds a line to `Cargo.toml`, and the next build downloads and compiles it:

```text
[dependencies]
rand = "0.9"
```

Then it's there under its name, without a `mod`: `rand::random::<u8>()`.

- `"0.9"` means: 0.9, or a newer one that promises to be compatible. For versions from 1.0 on, the
  first number says that something may break.
- `Cargo.lock` notes exactly which versions were used, so it's the same on every computer. Put it
  in git.
- https://docs.rs has the documentation of every crate, in the same form as the standard library's.

A crate can also be a folder on your computer. Big projects are often divided up like this:

```text
[dependencies]
money = { path = "../money" }
```

> **Footgun** Each crate is code by strangers that runs with your rights, and brings crates of its
> own (`cargo tree` shows them all). Rust doesn't protect you from a bad one. Look at who made it,
> how many use it, and whether you need it at all. Rust's standard library is small on purpose, so
> a few crates are normal: `rand`, `serde` for file formats, `clap` for options in the terminal.

> **In C** you copy the source into your project, or hope that the right version is installed.
> Copied code is rarely updated: security holes in old copies of the library zlib turned up in
> programs for years after they'd been fixed.
