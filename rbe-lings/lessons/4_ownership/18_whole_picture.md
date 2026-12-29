# Chapter 4 on one page

A summary to come back to.

## What you can do with each

| | `String` | `&String` or `&str` | `&mut String` |
|---|---|---|---|
| It is | the owner | a reference to read | a reference to change |
| How many at a time | one | any number | one, and no `&` |
| Frees the text at the end | yes | no | no |
| `let b = a;` | moves it | copies the address | moves it |
| Can you move the text out? | yes | no, only `clone` it | only if you put another in |

For numbers it's the same, except that you can always copy the number.

## What each one stores

| Type | Bytes | It stores |
|---|---|---|
| `i32` | 4 | the number |
| `&i32`, `&mut i32`, `&String` | 8 | a data address |
| `&str`, `&[i32]` | 16 | a data address and a length |
| `String` | 24 | a data address, a length and a capacity |

## The two addresses

- **Variable address** of `x`: where the variable itself is. You get it with `&x`.
- **Data address** of `x`: the address stored in `x`.

After `let r = &order;`, the data address of `r` is the variable address of `order`. A move keeps the data
address. Growing can change it.

## Three rules, and the bug that each one prevents

1. **Every value has one owner, and the owner frees it.** Without this: freed twice, or never.
2. **Many `&`, or one `&mut`.** Without this: a value changes or moves while something else reads it.
3. **A reference can't outlive the value.** Without this: it points to freed memory.

These rules are just as true in C, and every good book about C explains them. But in C you have to follow
them yourself, in every line. In Rust the compiler checks them.

## Which type should a parameter have?

- The function only reads it: `&str`, `&[i32]`, or a `&` to another type. For a single number, just `i32`:
  it's smaller than a reference.
- The function changes something that belongs to the caller: `&mut`.
- The function keeps the value, or uses it up: the value itself, such as `String`.

And what should it return? A `String` if the text is new, a `&str` if it's a part of a parameter.

## What the compiler's messages mean

- **borrow of moved value**: the value has a new owner. Borrow it with `&` instead of moving it.
- **cannot borrow as mutable because it is also borrowed as immutable**: a `&` reference is used again
  further down. Move that last use above the change.
- **cannot move out of ... behind a shared reference**: you only borrowed it. Use it through the reference,
  or `clone` it.
- **expected `i32`, found `&i32`**: you have a reference to the number. Follow it with `*`.
- **cannot return reference to local variable**: that variable is dropped here. Return the value itself.

If you're stuck, don't try `&` and `*` at random. Ask which type you *have* and which one is *wanted*, and
look at the table on the page "Passing a reference on".
