# A module in its own file

When the box gets big, give it its own file. Two things change:

**1.** The contents go into `money.rs`, **without** `mod money { }` around them. The file is the
box.

```rust,ignore
// money.rs
pub fn print_amount(cents: i32) {
    println!("{}.{:02}", cents / 100, cents % 100);
}
```

**2.** `main.rs` says that the module exists, with a semicolon instead of braces:

```rust,ignore
// main.rs
mod money;

fn main() {
    money::print_amount(1205);
}
```

`mod money;` means: "there is a module `money`, look for it in `money.rs` next to me". Everything
else stays as it was. That's all there is to it.

**Why must I announce it?** In Python a file is a module just by being there. Rust starts at
`main.rs` and follows the `mod` lines, so the program is exactly what you listed. An old copy or a
half-finished file in the same folder is never part of it by accident. The other side of this: if
you forget the `mod` line, Rust doesn't look at your new file at all.

> **In C** you write `#include "money.h"`, and the compiler *pastes the text* of that file right
> there. So you need a second file (the header) that repeats every first line, a trick to keep it
> from being pasted twice, and the right order of includes.

## The usual mistake in C

```c,wrong,quiet
int with_tip(int cents);          // money.h: the copy of the first line

int main(void) {
    printf("%d\n", with_tip(1000)); // not 1100
}
# #include <stdio.h>
# double real(double cents) __asm__("with_tip");
# double real(double cents) { return cents * 1.1; }
```

In money.c, somebody has changed it to `double with_tip(double cents)`, and forgotten the header.
Both files compile, each by itself. Then one passes a whole number and the other looks for a
decimal one in a different place. In Rust there's no copy that can be out of date.
