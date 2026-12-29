# Blanket impls, coherence and the orphan rule

## Blanket impls

An `impl` doesn't have to name a type. It can cover *every* type that meets a bound:

```rust,ignore
impl<T: Display + ?Sized> ToString for T { ... }   // in std
```

That's a **blanket impl**, and it's why every `Display` type has `.to_string()` without
writing anything. std is full of them: `impl<T> From<T> for T`, `impl<T, U: From<T>> Into<U> for T`
(implement `From`, get `Into` free), `impl<I: Iterator> IntoIterator for I`, and
`impl<T: ?Sized + Trait> Trait for &T` / `Box<T>` patterns that make references and boxes
"pass through" a trait.

## Extension traits

The most common use in your own code is the **extension trait**: you want to add a method to
a type you don't own (`str`, `Vec<T>`, every `Iterator`). You can't add inherent methods to a
foreign type, but you can define a trait and implement it for that type:

```rust
trait StrExt {
    fn word_count(&self) -> usize;
    fn is_shouting(&self) -> bool;
}

impl StrExt for str {
    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
    fn is_shouting(&self) -> bool {
        self.chars().any(char::is_alphabetic) && !self.chars().any(char::is_lowercase)
    }
}

fn main() {
    // The trait must be in scope (`use crate::StrExt;` from another module) for the method to show up.
    println!("{}", "the quick brown fox".word_count());
    println!("{}", "STOP IT".is_shouting());
}
```

Add a blanket impl and the extension reaches every type with some capability:

```rust
use std::fmt::Debug;

trait DebugExt {
    fn debug_len(&self) -> usize;
}

impl<T: Debug + ?Sized> DebugExt for T {
    fn debug_len(&self) -> usize {
        format!("{self:?}").len()
    }
}

fn main() {
    println!("{} {}", 12345.debug_len(), vec!["a"].debug_len()); // 5 5
}
```

Convention: name it `FooExt`, and keep it in a module people `use` deliberately. Crates such
as `itertools` (`Itertools` for every `Iterator`), `futures` (`StreamExt`) and `tokio`
(`AsyncReadExt`) are mostly extension traits.

## Coherence: at most one impl

Rust guarantees **coherence**: for any trait and type, there is at most one impl in the whole
program, so `x.to_string()` means the same thing everywhere. Two consequences:

**Overlap is forbidden.** Once you have `impl<T: Display> Describe for T`, you can't also
write `impl Describe for MyType`: if `MyType` is (or later becomes) `Display`, both would
apply. The compiler rejects the second impl with E0119 "conflicting implementations", even if
`MyType` isn't `Display` today, because adding a `Display` impl must not break the build.
(Specialisation, which would allow this, is still nightly-only.)

**The orphan rule.** You may write `impl Trait for Type` only if the trait *or* the type is
local to your crate. `impl Display for Vec<String>` is rejected (E0117: "only traits defined in
the current crate can be implemented for types defined outside of the crate"): if two crates
both did it, linking them together would give two impls. Generic parameters make this
subtler: `impl<T> ForeignTrait<LocalType> for T` is allowed (a local type appears before any
uncovered `T`), `impl<T> ForeignTrait for T` is not.

## The newtype workaround

To implement a foreign trait for a foreign type, wrap the type in a local one. This is
the newtype pattern. It's often used for type safety; here it's for coherence:

```rust
use std::fmt;

struct Csv(Vec<String>);

impl fmt::Display for Csv {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

fn main() {
    let row = Csv(vec!["a".into(), "b".into()]);
    println!("{row}");
}
```

The cost is that `Csv` hides `Vec`'s methods. Implementing `Deref<Target = Vec<String>>`
gives them back for reading (`row.len()`), though many prefer explicit accessors, since `Deref`
for non-pointer types can surprise readers. `From<Vec<String>>` and `into_inner()` make the
wrapping and unwrapping cheap to write; the wrapper itself costs nothing at run time.

## Traps

- **Method resolution picks inherent methods first.** If the type later gains an inherent
  method with the same name as your extension method, the inherent one wins silently.
- **A blanket impl in a library is a commitment.** Adding `impl<T: Display> MyTrait for T`
  later is a breaking change: downstream impls of `MyTrait` for their `Display` types now
  overlap.
- **`?Sized` on blanket impls.** Without it, `impl<T: Debug> DebugExt for T` doesn't cover
  `str` or `[u8]`, and `"abc".debug_len()` only works through auto-ref to `&str`.

### See also

- The Reference: [Trait implementation coherence](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence) and the [orphan rules](https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules)
- [Error E0117](https://doc.rust-lang.org/error_codes/E0117.html) and [E0119](https://doc.rust-lang.org/error_codes/E0119.html)
- The Book: [Using the newtype pattern to implement external traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#using-the-newtype-pattern-to-implement-external-traits-on-external-types)
- RFC 2451, [re-rebalancing coherence](https://rust-lang.github.io/rfcs/2451-re-rebalancing-coherence.html)
