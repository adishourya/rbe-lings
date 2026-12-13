# Initialise once: OnceCell, OnceLock and LazyLock

A very common kind of interior mutability is "this value is computed the first time someone
asks, and never changes after that": a parsed config, a compiled regex, a lookup table, a cached
expensive result. Writing that with `RefCell<Option<T>>` works, but every read then pays for a
runtime borrow check and hands out a `Ref` guard instead of a plain `&T`. The *once* types do
better: after initialisation they give out ordinary `&T` references, forever.

- `std::cell::OnceCell<T>`: single-threaded (not `Sync`). Filled by `get_or_init(f)` or `set(v)`.
- `std::sync::OnceLock<T>`: the same API, `Sync`; the initialiser runs at most once, even if
  several threads race for it.
- `std::cell::LazyCell<T, F>`: single-threaded; the initialising closure is stored up front and
  runs on the first deref.
- `std::sync::LazyLock<T, F>`: the thread-safe `LazyCell`, and the usual choice for `static`s.

## `OnceCell`: a write-once slot

```rust
use std::cell::OnceCell;

struct Document {
    text: String,
    words: OnceCell<usize>, // computed lazily, behind `&self`
}

impl Document {
    fn word_count(&self) -> usize {
        *self.words.get_or_init(|| {
            println!("(counting...)");
            self.text.split_whitespace().count()
        })
    }
}

fn main() {
    let d = Document { text: "the quick brown fox".into(), words: OnceCell::new() };
    println!("{}", d.word_count()); // prints "(counting...)" then 4
    println!("{}", d.word_count()); // just 4
}
```

Why can `get_or_init` return `&T` from `&self` when `RefCell` can't? Because a `OnceCell` is
only ever written *once*, while it is still empty. Once it holds a value, nothing can overwrite
it (`set` on a full cell returns `Err(value)`), so a `&T` into it can never be invalidated. The
only mutable operations (`take`, `get_mut`, `into_inner`) need `&mut self`.

## `OnceLock` and `LazyLock`: global, thread-safe state

`static`s must be initialised by a constant expression, so you can't write
`static TABLE: HashMap<..> = build();`. And `static mut` is out: in edition 2024 you can't even
take a reference to one. `OnceLock` and `LazyLock` fill that gap:

```rust
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

// Built on first use, from whichever thread gets there first.
static UNITS: LazyLock<HashMap<&'static str, f64>> = LazyLock::new(|| {
    HashMap::from([("km", 1000.0), ("m", 1.0), ("cm", 0.01)])
});

// Set once at startup by `main`, read everywhere afterwards.
static APP_NAME: OnceLock<String> = OnceLock::new();

fn to_metres(n: f64, unit: &str) -> Option<f64> {
    UNITS.get(unit).map(|f| n * f)
}

fn main() {
    APP_NAME.set("units".to_string()).unwrap();
    println!("{}: {:?}", APP_NAME.get().unwrap(), to_metres(2.5, "km"));
}
```

If several threads race on a `OnceLock::get_or_init`/`LazyLock` deref, exactly one runs the
initialiser; the others *block* until it is done, then all see the same value.

Use `LazyLock` when the initialiser is known where the static is declared; use `OnceLock` when the
value is decided at runtime (from arguments, from a config file) or when you need `set` to fail
loudly if someone initialises twice.

## Traps

- **Re-entrant initialisation.** If the initialiser of a cell reaches the same cell again,
  `OnceCell` panics and `OnceLock` deadlocks. Keep initialisers self-contained.
- **A panicking initialiser** leaves `OnceCell`/`OnceLock` empty: the next caller tries again.
  A panicking `LazyLock` initialiser *poisons* it: every later access panics too.
- **Statics are never dropped.** A `LazyLock<File>` is never closed by `Drop`. That's usually
  fine, but don't rely on destructors of globals.
- **Global state is still global state.** It makes tests depend on each other's order. Prefer
  passing values in; use a once-static for true constants that are just expensive to build.

## See also

- [`OnceCell`](https://doc.rust-lang.org/std/cell/struct.OnceCell.html),
  [`OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html),
  [`LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html),
  [`LazyCell`](https://doc.rust-lang.org/std/cell/struct.LazyCell.html)
- The Reference: [Static items](https://doc.rust-lang.org/reference/items/static-items.html)
- The edition guide: [Disallow references to `static mut`](https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html)
