# Different types in one list: `dyn`

In chapter 10, drinks and gift boxes were both `Priced`. Now put them on one bill. `Vec<T>` has a
single `T`, so that won't do. And `impl Priced` means "one type, which the compiler knows". You
need "any type at all with this trait", and that's `dyn Priced`:

```rust
trait Priced {
    fn cents(&self) -> i32;
}

struct Drink;
struct GiftBox {
    items: i32,
}

impl Priced for Drink {
    fn cents(&self) -> i32 {
        300
    }
}
impl Priced for GiftBox {
    fn cents(&self) -> i32 {
        150 + self.items * 400
    }
}

fn main() {
    let bill: Vec<Box<dyn Priced>> = vec![Box::new(Drink), Box::new(GiftBox { items: 2 })];
    let total: i32 = bill.iter().map(|thing| thing.cents()).sum();
    println!("{total}"); // 1250
}
```

`dyn` is short for *dynamic*: which `cents` to call is looked up while the program runs. Since the
types have different sizes, they're behind a `Box` (or a `&`: `&dyn Priced`).

So there are three ways to say "one of several":

- **An enum** if you know all the cases: payment is cash, card or voucher. `match` checks them all.
- **Generics, `impl Trait`** if each call has one type. The fastest.
- **`dyn Trait`** if the types are mixed, or others may add new ones later, such as plugins.

> **Curious?** How does it find the right function? Beside the address of the value there's a
> second one, of a small table with the type's functions. So a `&dyn Priced` is twice as large as a
> `&Drink`.

> **In C** you'd build that table by hand, as a struct of function pointers. The Linux kernel does
> so everywhere. Forget to fill in one, and the call jumps to address zero. In Rust, a missing
> method doesn't compile.
