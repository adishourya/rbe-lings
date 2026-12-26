# You can't lend what's about to vanish

```rust,compile_fail
fn greeting(name: &str) -> &str {
    let text = format!("Hello, {name}!");
    &text // error: cannot return reference to local variable `text`
} // `text` is cleaned up here...
# fn main() {}
```

The caller would get the address of something that no longer exists. In Rust that doesn't compile.
The answer is nearly always: give back the thing itself, not a reference to it. Then it moves out
to the caller, and is cleaned up there.

```rust
fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    println!("{}", greeting("Ann"));
}
```

But `year` in the last exercise gave back a `&str`, and that was fine. It was a part of what came
**in**, and that still belongs to the caller.

So, for giving back text:

- something new: `String`
- a part of what you were lent: `&str`

> **Curious?** How does Rust know which parameter a returned `&str` belongs to? With one borrowed
> parameter there's only one answer. With two you have to tell it. You do that with a *lifetime*, a
> name like `'a`, and they get chapter 12. Until then, giving back a `String` is always a good way
> out.

## The usual mistake in C

```c,wrong
char *make_order(int cups) {
    char order[20];
    sprintf(order, "%d x tea", cups);
    char *result = order;
    return result;                  // the address of something that ends here
}

int main(void) {
    printf("%s\n", make_order(2));
}
# #include <stdio.h>
```

It compiles, with a warning at best. Often it even seems to work, because nothing has used that
memory yet. The next function call overwrites it.
