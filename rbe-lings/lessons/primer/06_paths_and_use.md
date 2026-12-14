# Paths, `::` and `use`

**The quirk:** Rust has two kinds of "dot". `::` walks through *names* (modules, types, enum
variants). `.` reaches into a *value* (fields and methods). Python uses `.` for both.

## `::` for names, `.` for values

```python
import math
math.sqrt(2.0)       # module . function
s = str("hi")
s.upper()            # value . method
```

```rust
fn main() {
    let x = std::f64::consts::PI; // crate :: module :: module :: constant
    let s = String::from("hi"); // type :: associated function
    let o: Option<i32> = Option::None; // enum :: variant
    println!("{} {} {:?}", x.sqrt(), s.to_uppercase(), o); // value . method
}
```

A quick test: is the thing on the left a *value you could print*? Use `.`. Is it a module, a
type or an enum? Use `::`.

Getting it wrong gives a clear error. `String.from("hi")` says
"expected value, found struct `String`"; `s::len()` says "use of unresolved module or unlinked
crate `s`".

## `use` is `from ... import ...`

| Python | Rust |
| --- | --- |
| `from collections import Counter` | `use std::collections::HashMap;` |
| `import os.path` | `use std::path;` then `path::Path` |
| `from a import b, c` | `use a::{b, c};` |
| `import numpy as np` | `use std::fmt as f;` (rare) |

`use` only makes a short name available. You could always write the full path instead:
`std::collections::HashMap::new()` works without any `use`.

## Why `use std::fmt;` and then `fmt::Display`?

Chapter 00's Display page writes:

```rust
use std::fmt;

struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}°C", self.0)
    }
}

fn main() {
    println!("{}", Celsius(21.5));
}
```

`use std::fmt;` imports the **module** `fmt`, like `import os` rather than `from os import *`.
After that, `fmt::Display`, `fmt::Formatter` and `fmt::Result` name three things inside it. This
style is common when the short names would clash: `fmt::Result` is not the usual `Result`.
(What `impl ... for` means is the structs and traits lesson.)

## Where names come from

- `std::...`: the standard library, always available (like Python's stdlib).
- A crate name, e.g. `rand::...`: a dependency from `Cargo.toml` (like a pip package).
- `crate::...`: the root of *your own* project. Like an absolute import of your package.
- `super::...`: the parent module. Like `from .. import x`.
- `self::...`: the current module. Like `from . import x`.

Some names need no `use` at all: `String`, `Vec`, `Option`, `Some`, `None`, `Ok`, `Err`,
`println!`. They are in the *prelude*, Rust's version of Python's builtins.

In tests you'll see `use super::*;`: "import everything from the module above", i.e. the code
being tested.

## Where the book covers this

- [Modules](https://doc.rust-lang.org/rust-by-example/mod.html)
- [The `use` declaration](https://doc.rust-lang.org/rust-by-example/mod/use.html)
- [`super` and `self`](https://doc.rust-lang.org/rust-by-example/mod/super.html)
- [Enums: use](https://doc.rust-lang.org/rust-by-example/custom_types/enum/enum_use.html)
