# From one file to another

`main.rs` says `mod money;` and `mod shop;`. How does `shop.rs` use something from `money.rs`? Not
like this:

```rust,ignore
// shop.rs
pub fn print_tea() {
    money::print_amount(350); // error: use of unresolved module or unlinked crate `money`
}
```

A path starts from the module you're **in**, and `shop` has no `money` inside it. They're
neighbours. Picture the program as a tree:

```text
crate            <- main.rs
├── money        <- money.rs
└── shop         <- shop.rs
```

`crate` is the name for the top of your own program. So the full address works from anywhere:

```rust,ignore
// shop.rs
use crate::money::print_amount;

pub fn print_tea() {
    print_amount(350);
}
```

- `crate::money` starts at the top, like `/home/ada/money` for files.
- `super::money` goes one step up first, like `../money`.
- `self::price` means "here, in this module", like `./price`. You'll rarely need it.

Use `crate::` unless you have a reason not to. It stays right when you move the file.

Two things surprise nearly everyone:

- **Don't write `mod money;` again in `shop.rs`.** That would announce a second module, inside
  `shop`, and Rust would look for a file `shop/money.rs`.
- **A `use` in `main.rs` counts only in `main.rs`.** Each file has its own.

> **Curious?** Why "crate"? It's the word for one whole program or library, like a package in
> Python. You'll use other people's crates in chapter 9. Their names stand where `crate` stands
> here.
