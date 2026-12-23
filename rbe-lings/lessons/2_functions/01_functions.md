# Functions

On the invoice you wrote the same long `println!` three times. A function lets you write it once
and give it a name:

```rust
fn print_amount(cents: i32) {
    println!("{}.{:02}", cents / 100, cents % 100);
}

fn main() {
    print_amount(4000); // 40.00
    print_amount(840); // 8.40
}
```

`cents` is a *parameter*: a variable that gets its value from whoever calls the function. You must
write its type. Rust works out types inside a function, but at the edges you say them, so that you
can use a function by reading its first line only.

The order in the file doesn't matter: `main` may use a function that's written below it.

## Giving something back

`-> i32` says what type comes back. The value is the **last line, without a semicolon**:

```rust
fn with_vat(net: i32) -> i32 {
    let vat = net * 21 / 100;
    net + vat
}

fn main() {
    let gross = with_vat(4000);
    println!("{gross}"); // 4840
}
```

**Why no `return`?** In Rust a whole block has a value: that of its last line. A `;` means "do this
and throw the value away". So with a `;` after `net + vat`, nothing would be left to give back, and
you'd see this error. You'll meet it often:

```text
error[E0308]: mismatched types
  |
1 | fn with_vat(net: i32) -> i32 {
  |    --------              ^^^ expected `i32`, found `()`
  |
3 |     net + vat;
  |              - help: remove this semicolon to return this value
```

`()` is Rust's word for "nothing useful", a little like `None` in Python.

> **Curious?** Can a parameter have a default value, as in Python? No. You write a second function
> with another name instead. The authors wanted every call to show everything that goes in.

## The usual mistake in C

```c,wrong,quiet
int with_tip(int cents) {
    int total = cents + cents / 10;
    printf("(calculated %d)\n", total);
}                                    // forgot `return total;`

int main(void) {
    printf("%d\n", with_tip(1000));  // some other number
}
# #include <stdio.h>
```

The caller gets whatever was left over. Many compilers only warn. Python quietly gives you `None`.
In Rust it doesn't compile.
