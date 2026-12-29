# Two addresses: variable address and data address

You know what you can do with a reference. This page shows what it's made of. For that you need to tell
**two addresses** apart. This course always calls them by the same names:

- The **variable address** of `x` is where the variable `x` itself is in memory. You get it with `&x`.
- The **data address** of `x` is the address that's **stored in** `x`. It says where the data of `x` is.

Every variable has a variable address. But only some have a data address: a reference and a `String`
have one, an `i32` doesn't, because its number is stored in the variable itself.

## A reference to a number

```rust
fn main() {
    let price = 350;
    let p = &price;
    println!("{p}"); // 350
    println!("{p:p}"); // something like 0x7ffd3a1c: the data address of p
}
```

```text
        variable address    what's stored in it
price   0x200               350
p       0x100               0x200   ◄── the data address of p
```

(All addresses on this page are made up. Yours are longer, and different on every run.)

`let p = &price;` takes the **variable address of `price`** and stores it in `p`. From then on it's the
**data address of `p`**. It's one number, and what you call it depends on which variable you're talking
about.

So a **reference** is a value that stores an address. `p` is a variable like any other, so it has a
variable address of its own, 0x100.

## A reference to a `String`

A `String` has a data address too, so now there are three addresses:

```text
r: &String           order: String        heap
at 0x100             at 0x200             at 0x900
┌───────────────┐    ┌───────────────┐    ┌───┬───┬───┐
│ address 0x200 ┼───►│ address 0x900 ┼───►│ T │ e │ a │
└───────────────┘    │ length  3     │    └───┴───┴───┘
                     │ capacity 3    │
                     └───────────────┘
```

| variable | variable address | data address |
|---|---|---|
| `r` | 0x100 | 0x200, the variable address of `order` |
| `order` | 0x200 | 0x900, where the letters are |

From `r` to the letters it takes two steps: first to `order`, then to the letters.

## How to print them

`{:p}` prints an address:

| | variable address | data address |
|---|---|---|
| `order`, a `String` | `println!("{:p}", &order)` | `println!("{:p}", order.as_ptr())` |
| `r`, a reference | `println!("{:p}", &r)` | `println!("{:p}", r)` |

For the variable address it's always `&`. The data address of a reference is the reference itself, so
you print `r`. A `String` stores more than an address, so there you ask for it with `as_ptr()`.

> **Footgun** `r.as_ptr()` is **not** the data address of `r`. Rust follows `r` to `order` first, so you
> get the data address of `order`: the letters.

## How many bytes?

`size_of` tells you how many bytes a type takes. The type goes between `::<` and `>`:

```rust
fn main() {
    println!("{}", size_of::<i32>()); // 4
    println!("{}", size_of::<&i32>()); // 8
    println!("{}", size_of::<String>()); // 24
    println!("{}", size_of::<&String>()); // 8
}
```

- **`i32`: 4.** The name says 32 bits, and that's 4 bytes.
- **`&i32`: 8.** An address has 64 bits on nearly every computer today. So the reference is bigger than
  the number it points to!
- **`String`: 24.** Three numbers of 8 bytes: data address, length and capacity. The letters are on the
  heap and don't count. So it's 24 for "Tea" and for a whole book.
- **`&String`: 8.** One address: the variable address of the `String`.

## What gets copied?

| You write | Bytes copied | Are the letters copied? |
|---|---|---|
| `let r = &order;` | 8 | no |
| `let yours = order;` (a move) | 24 | no |
| `let yours = order.clone();` | 24 | yes, all of them |

So a longer text makes neither borrowing nor moving slower. Only `clone` takes longer.

## What a reference doesn't store

Those 8 bytes don't say who the owner is, whether it's a `&` or a `&mut`, or where the borrow ends. The
compiler checks all that, and it's not in the finished program. There, a `&i32` and a `&mut i32` are
plain addresses, like a pointer in C, and just as fast.

> **In Python** every variable stores an address, even for a number. And every value also stores its
> type and a count of who uses it, so an `int` takes 28 bytes. In Rust you choose: an `i32` is the
> number, and a `&i32` is its address.
