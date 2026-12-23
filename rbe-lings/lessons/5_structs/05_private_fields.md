# A type that guards itself

An account should never go below zero. `withdraw` checks that. But anyone can write
`account.cents = -500;` and walk past it. In its own module, the type can close that door:

```rust
mod account {
    pub struct Account {
        cents: i32, // no `pub`: private
    }

    impl Account {
        pub fn new() -> Self {
            Self { cents: 0 }
        }

        pub fn deposit(&mut self, cents: i32) {
            if cents > 0 {
                self.cents += cents;
            }
        }

        pub fn cents(&self) -> i32 {
            self.cents
        }
    }
}

fn main() {
    let mut a = account::Account::new();
    a.deposit(500);
    println!("{}", a.cents());
    // a.cents = -500; // error: field `cents` of struct `Account` is private
}
```

`pub struct` makes the type public, but its fields stay private until each gets its own `pub`. So
outside this module, `new` is the only way to make an account, and `deposit` the only way to change
one. If the amount is ever wrong, the mistake is in this one file.

- **Private fields** if there's a rule to protect.
- **Public fields** if any combination is fine, like the x and y of a point.

> **Curious?** Why is a method called `cents` like the field? They can't be mixed up: `a.cents()`
> is the method, `a.cents` the field. Rust doesn't write `get_cents`.

## The usual mistake in C

```c,wrong
struct list { int *items; int len; int room; };

int main(void) {
    struct list l = { malloc(4 * sizeof(int)), 0, 4 };
    l.len = 6;                      // "I'll just set it"
    for (int i = 0; i < l.len; i++) // writes past the 4 we have
        l.items[i] = i;
    printf("%d\n", l.items[5]);
    free(l.items);
}
# #include <stdio.h>
# #include <stdlib.h>
```

`len` must never be larger than `room`. Only a comment could say so, and everybody can write to it.
This one writes over memory that belongs to something else. Rust's own list type keeps its length
private for exactly this reason.
