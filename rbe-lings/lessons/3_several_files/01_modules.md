# A place for things that belong together

The expense program is growing. There are functions about money, functions about dates, and `main`
in between. A **module** is a named box for functions that belong together:

```rust
mod money {
    pub fn print_amount(cents: i32) {
        println!("{}.{:02}", euros(cents), cents % 100);
    }

    fn euros(cents: i32) -> i32 {
        cents / 100
    }
}

fn main() {
    money::print_amount(1205); // 12.05
}
```

- `mod money { ... }` makes the box.
- `money::print_amount` means "`print_amount` from `money`". `::` goes into a module, where Python
  uses a dot.
- `pub` (*public*) lets the outside use it. Without `pub`, a function is **private**: only code
  inside the module can call it. `main` can't call `money::euros`.

**Why is private the default?** Whatever nobody outside can use, you can change or throw away
without breaking anything. Making something public later is easy. Taking it back isn't, once others
use it.

> **In C** it's the other way round: every function can be used from everywhere, unless you write
> `static` in front. Two files that both have a function `print` can't be put in one program.
> That's why C libraries give every name a prefix, like `png_read_row`. In Rust, `money::print` and
> `report::print` don't get in each other's way.

> **Curious?** And Python? There an underscore, `_euros`, asks others politely to stay away.
> Nothing stops them.
