# Which reference is it?

In chapter 4, a function gave back a `&str` that was part of what came in. With one borrowed
parameter that's clear. With two, it isn't:

```rust,compile_fail
fn longer(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}
# fn main() {}
```

```text
error[E0106]: missing lifetime specifier
help: this function's return type contains a borrowed value, but the signature does not say
      whether it is borrowed from `a` or `b`
```

Why does the compiler need to know? Because of the caller:

```rust,ignore
let result;
{
    let word = String::from("teapot");
    result = longer("tea", &word);
} // word is cleaned up here
println!("{result}"); // does result still exist? It depends on which one it was
```

The compiler checks each function on its own and looks only at the first line of the others. So the
first line has to say it. You do that with a **lifetime**, a name with a `'` in front:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let word = String::from("teapot");
    println!("{}", longer("tea", &word));
}
```

Read it as: "the result is valid as long as both `a` and `b` are". `'a` is only a label that ties
the three together, like `T` for types. `<'a>` introduces it.

**A lifetime doesn't change how long anything lives.** It only describes it, so that the compiler
can check. The code above with the inner braces now gives a clear error at the caller: `word` does
not live long enough.

If the result can only come from one of them, tie just that one:

```rust
fn first_or<'a>(list: &'a str, separator: &str) -> &'a str {
    match list.split_once(separator) {
        Some((first, _)) => first,
        None => list,
    }
}

fn main() {
    println!("{}", first_or("tea,cake", ",")); // the "," may be long gone
}
```

## The usual mistake in C

```c,wrong
const char *longer(const char *a, const char *b) {
    return strlen(a) > strlen(b) ? a : b;
}

int main(void) {
    char *word = strdup("teapot");
    const char *result = longer("tea", word);
    free(word);             // done with it... or not?
    printf("%s\n", result); // reads memory that's been given back
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

The first line of `longer` is the same as in Rust, but nobody asks the question. To find this,
you'd have to read inside `longer` and think of it when you write `free`, perhaps a hundred lines
further down.
