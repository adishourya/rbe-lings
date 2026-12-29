# Going through a list, three ways

```rust
fn main() {
    let mut names = vec![String::from("tea"), String::from("cake")];

    for name in &names {
        println!("{name}"); // looks: name is a &String
    }
    for name in &mut names {
        name.push_str("!"); // changes them in place
    }
    for name in names {
        println!("{name}"); // takes them out: name is a String
    }
    // `names` is gone now: the last loop took it
}
```

It's chapter 4 again: `&` looks, `&mut` changes, and nothing at all takes. If you see "borrow of
moved value" after a loop, you forgot the `&`.

Do you need the position too?

```rust
fn main() {
    let names = vec!["tea", "cake"];
    for (i, name) in names.iter().enumerate() {
        println!("{}. {name}", i + 1);
    }
}
```

`names.iter()` is the long way to say `&names` in a loop. `enumerate` adds the numbers, as in
Python. In chapter 13 you'll see what else can come after such a dot.

## The usual mistake in C and C++

```c,wrong
int main(void) {
    int *amounts = malloc(2 * sizeof(int));
    amounts[0] = 350; amounts[1] = 405;
    int *highest = &amounts[1];                 // remember the highest
    amounts = realloc(amounts, 1000 * sizeof(int)); // make room for more
    printf("%d\n", *highest);                   // where is that now?
    free(amounts);
}
# #include <stdio.h>
# #include <stdlib.h>
```

`realloc` may move everything, and then `highest` points to memory that's been given back. In Rust,
`let highest = &amounts[1];` is a reference, and `amounts.push(...)` doesn't compile while you still use
it.
