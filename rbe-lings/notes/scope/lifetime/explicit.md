`'a` is a name for a lifetime, the way `T` is a name for a type. `foo<'a>` reads as "for some
lifetime `'a`".

<!-- page -->

### How to read it

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("tea", "coffee"));
}
```

In words: "the result comes from `a` or from `b`, so use it only as long as *both* are still there."
You need this because the compiler doesn't look inside the function when it's called.

### In C, and why Rust differs

`char *strchr(const char *s, int c)` returns a pointer into `s`. So you mustn't free `s` while
you're using the result. That's in the documentation. C functions are full of such rules, and `'a`
is the way to write one down so that the compiler can check it.

The apostrophe looks strange, but the notation had to be short. It resembles the way ML writes its
type variables.
