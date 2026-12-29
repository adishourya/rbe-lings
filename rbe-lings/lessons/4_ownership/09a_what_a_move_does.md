# What a move does in memory

```rust
fn main() {
    let s = String::from("Hello!");
    println!("{:p} {:p}", &s, s.as_ptr());

    let moved = s;
    println!("{:p} {:p}", &moved, moved.as_ptr());
}
```

Each line prints first the variable address, then the data address. One run printed this:

```text
0x7ffe52f12d00  0x5b34773afd50
0x7ffe52f12da0  0x5b34773afd50
```

- The **variable address** has changed: `s` and `moved` are two variables, and each has its own.
- The **data address** is the same: the letters are still where they were.

```text
stack                                      heap
s         ┌──────────────────────────┐
...2d00   │ address, length, capacity│───┐    ┌─────────────┐
          └──────────────────────────┘   ├───►│ H e l l o ! │
moved     ┌──────────────────────────┐   │    └─────────────┘
...2da0   │ address, length, capacity│───┘    ...fd50
          └──────────────────────────┘
```

(The **stack** is the part of memory where a function's variables are stored.)

So `let moved = s;` isn't a new name for the same variable. It makes a **second variable**, and copies
the 24 bytes of `s` into it: data address, length and capacity. The letters aren't copied, and they
don't move.

## What happens to the old variable?

In memory, nothing. Its 24 bytes may still be there. But the compiler doesn't let you use `s` any more,
and doesn't drop it at the end of its scope. That's the only difference between a move and a copy:

| | bytes copied | the old variable |
|---|---|---|
| `i32` (copied) | 4 | you can still use it |
| `&String` (copied) | 8 | you can still use it |
| `String` (moved) | 24 | the compiler doesn't let you use it |

## C does the same

```c,quiet
struct text { char *where; int length; };

int main(void) {
    char letters[] = "Hello!";
    struct text a = { letters, 6 };
    struct text b = a;                            // copies the struct
    printf("%d\n", &a == &b);                     // 0: two variables
    printf("%d\n", a.where == b.where);           // 1: the same letters
}
# #include <stdio.h>
```

But in C you can go on using both `a` and `b`, and nothing tells you which one should be used to call
`free`.

## Why copy the 24 bytes at all?

Because the value often has to go to another function. When a function returns, its variables are gone.
So a `String` that it returns has to be stored in a variable of the caller. For every move there's one
rule: **the variable address can change, but the data address stays the same.**

It *can* change, but it doesn't have to: the compiler may leave out the copy if that makes no
difference to your program. So use addresses to understand what happens, but don't write programs that
depend on them.

## How to compare addresses in a program

`format!` with `{:p}` gives you an address as a text. So you can keep the address from before the move,
and compare it with the one after:

```rust
fn main() {
    let s = String::from("Hello!");
    let before = format!("{:p}", s.as_ptr());
    let moved = s;
    println!("{}", before == format!("{:p}", moved.as_ptr())); // true
}
```

`before` is a text of its own. It doesn't borrow `s`, so `s` can still move.

> **Footgun** In a function with a parameter `text: &String`, `text` is a reference to the caller's
> `String`. So `format!("{:p}", text)` gives you the variable address of that `String`. With `&text` you'd
> get the variable address of the parameter `text` itself.
