# A reference can't outlive its value

```rust,compile_fail
fn greeting(name: &str) -> &str {
    let text = format!("Hello, {name}!");
    &text // error: cannot return reference to local variable `text`
} // `text` is cleaned up here...
# fn main() {}
```

`text` is dropped at the end of the function. So the caller would get a reference to something that no
longer exists. That's called a *dangling* reference, and in Rust it doesn't compile.

The solution is nearly always to return the value itself, not a reference to it. Then it moves to the
caller, who becomes its owner:

```rust
fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    println!("{}", greeting("Ann"));
}
```

But in the last exercise `year` returned a `&str`, and that worked. That's because the slice was a part of
the **parameter**, and that text belongs to the caller. So it still exists after the function returns.

So if your function returns text:

- A new text: return a `String`.
- A part of a text it borrowed: return a `&str`.

> **Curious?** How does Rust know which parameter a returned `&str` belongs to? If the function has only
> one reference as a parameter, it has to be that one. If it has two, you have to say which. You do that
> with a *lifetime*, a name like `'a`, in chapter 12. Until then you can always return a `String`.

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

This compiles, at best with a warning. Often it even seems to work, because nothing has used that memory
yet. The next function call may overwrite it.
