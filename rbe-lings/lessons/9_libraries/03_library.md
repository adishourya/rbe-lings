# A library and a program

`main.rs` is hard to test and can't be used by another program. So projects that grow have two
parts:

```text
expenses/
├── Cargo.toml
├── src/
│   ├── lib.rs      the library: everything that can be used
│   ├── money.rs    a module of the library
│   └── main.rs     the program: small, uses the library
└── tests/
    └── totals.rs   tests that use the library from outside
```

`lib.rs` is the top of the library, as `main.rs` is the top of the program. **They're two separate
crates** in one package. So `main.rs` gets to the library by the name of the package, not with
`crate`:

```rust,ignore
// src/lib.rs
pub mod money;
```

```rust,ignore
// src/main.rs
use expenses::money::euros;

fn main() {
    println!("{}", euros(350));
}
```

Everybody trips over this once: don't write `mod money;` in `main.rs` too. Then the file would be
in both, as two different modules. The `mod` line goes in `lib.rs`, and `main.rs` only has `use`.

A package called `my-shop` is `my_shop` in the code, since `-` means minus there.

Files in `tests/` are each a small program of their own. They see only what's `pub`, like somebody
else who uses your library. That makes them a good check on whether it's pleasant to use.
