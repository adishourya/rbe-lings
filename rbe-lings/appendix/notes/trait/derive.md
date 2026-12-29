Some traits are so predictable that the compiler can write them: comparing, copying, printing for
debugging. You ask for them with `#[derive(...)]`.

<!-- page -->

### Which ones?

| Trait | Gives you | Use it |
| --- | --- | --- |
| `Debug` | `{:?}` | nearly always |
| `Clone` | `.clone()` | if copying makes sense |
| `Copy` | copies instead of moves | small types without memory of their own |
| `PartialEq`, `Eq` | `==` | often, tests need it too |
| `Hash` | usable as a `HashMap` key | together with `Eq` |
| `PartialOrd`, `Ord` | `<`, sorting | if there's a natural order |
| `Default` | a standard value | for settings |

### In C, and why Rust differs

You can't write `a == b` for C structs. People use `memcmp`, which also compares the unused bytes
between the fields, so two equal structs may come out "different".

Why isn't everything derived automatically? Because each is a promise. If your type is `Copy`,
others rely on that, and you can't put a `String` in it later. For passwords you don't want `Debug`.
So you choose.

And why `PartialEq` next to `Eq`? Because of floats: `NaN` isn't equal to itself. That's also why an
`f64` can't be the key of a `HashMap`.
