# A function without a name: closures

`list.sort()` sorts by value. But by price, or by the length of the name? You have to tell `sort` what to
go by, and that's a small piece of code. A **closure** is a function without a name, written right
where it's needed.

```rust
fn main() {
    let add_vat = |net: i32| net + net * 21 / 100;
    println!("{}", add_vat(1000)); // 1210

    let mut names = vec!["milk", "tea", "biscuit"];
    names.sort_by_key(|name| name.len());
    println!("{names:?}"); // ["tea", "milk", "biscuit"]
}
```

Between the bars are the parameters, and after them comes the result. The types can usually be left
out, because the compiler sees how it's used. For more than one line, use `{ }`.

What makes it more than a short `fn`: **it can use the variables around it.**

```rust
fn main() {
    let percent = 21;
    let add_vat = |net: i32| net + net * percent / 100; // uses `percent`
    println!("{}", add_vat(1000));

    let mut total = 0;
    let mut add = |cents| total += cents; // changes `total`
    add(350);
    add(405);
    println!("{total}"); // 755
}
```

It borrows what it uses, and only as strongly as needed: `&percent` to look, `&mut total` to
change. The rules of chapter 4 hold as always. So while `add` is still in use, nobody else can
touch `total`.

If the closure should own what it uses, write `move` in front: `move |net| ...`. You'll need that
when it lives longer than the function that made it.

> **In Python** it's `lambda`, for one expression only. And there it looks up the variable *later*:
> closures made in a loop over `i` all see the last `i`. In Rust, each has what it borrowed or
> moved.

## The usual mistake in C

```c,wrong
typedef struct { int percent; } context;

int add_vat(int net, void *data) { return net + net * ((context *)data)->percent / 100; }

void *remember(void) {
    context *c = malloc(sizeof *c);
    c->percent = 21;
    free(c);           // "we're done with it here"
    return c;          // but the callback still needs it
}

int main(void) {
    void *data = remember();
    printf("%d\n", add_vat(1000, data));
}
# #include <stdio.h>
# #include <stdlib.h>
```

A C function can't take variables along, so you pass a `void *` with "its things" beside it. The
compiler knows neither what's behind it nor whether it's still there. Here it isn't. In Rust, the
closure is one value that owns or borrows its things, and is checked like any other.
