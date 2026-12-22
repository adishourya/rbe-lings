The opposite of `if let`: "this should be a `Some`; if it isn't, stop here". The rest of the
function goes on without extra indentation.

<!-- page -->

### When to use it

At the top of a function, to get rid of the bad cases:

```rust
fn domain(email: &str) -> Option<&str> {
    let Some((_, domain)) = email.split_once('@') else {
        return None; // not an address
    };
    Some(domain)
}

fn main() {
    println!("{:?} {:?}", domain("ada@example.org"), domain("ada"));
}
```

If you'd only pass on the `None` or the `Err`, `?` is shorter still (chapter 15).

### In C, and why Rust has it

It's the familiar `if (p == NULL) return -1;` at the start of a function. The difference: in C you
can forget the `return`, and carry on with a null pointer. The `else` of a `let ... else` *has to*
leave, with `return`, `break`, `continue` or a panic, and the compiler checks it. That's why the
variable is certain to exist afterwards.
