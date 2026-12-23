# Variants that carry something

You pay in cash, by card, or with a voucher. A card has a number, a voucher has a code and a value,
and cash has nothing to remember. Each variant can bring its own data:

```rust
enum Payment {
    Cash,
    Card(String),
    Voucher { code: String, cents: i32 },
}

fn describe(payment: &Payment) -> String {
    match payment {
        Payment::Cash => String::from("cash"),
        Payment::Card(number) => format!("card {number}"),
        Payment::Voucher { code, cents } => format!("voucher {code} worth {cents}"),
    }
}

fn main() {
    let p = Payment::Card(String::from("...4411"));
    println!("{}", describe(&p)); // card ...4411
    let v = Payment::Voucher { code: String::from("XMAS"), cents: 500 };
    println!("{}", describe(&v));
    println!("{}", describe(&Payment::Cash));
}
```

In `Payment::Card(number)`, `number` is a new variable that gets what's inside. That's the only way
to the number: you can't ask for it without checking that it's a card.

Since `describe` borrows the payment, `number` is a reference as well. So `match` doesn't take the
payment apart, it only looks.

## The usual mistake in C

```c,wrong,quiet
struct payment {
    int kind;                            // 0 cash, 1 card, 2 voucher
    union { const char *card; int cents; } u; // shares one place in memory
};

int main(void) {
    struct payment p = { 2, { .cents = 500 } };
    if (p.kind != 0)                     // forgot that there are vouchers too
        printf("card at %p\n", (void *)p.u.card); // 500, read as an address
}
# #include <stdio.h>
```

A `union` puts several things in the same place, and *you* have to remember which one it is. Here
the number 500 is taken for the address of a text. If you printed it with `%s`, the program would
crash. If an attacker chose the number, they'd choose what to read. A Rust enum works the same way
inside, but the only way in is `match`.
