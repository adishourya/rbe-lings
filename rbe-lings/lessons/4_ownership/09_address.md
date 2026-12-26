# What a reference is made of

You know what `&` allows. Now let's look at what it *is*. That explains most of what seems odd about
references.

## Variables have a place, too

Each running function has its own piece of memory for its variables, the **stack**. It's there when
the function starts, and gone when it returns. So every variable has a place, and a place has a
number: its **address**.

A reference is that number, kept in a variable of its own:

```rust
fn main() {
    let price = 350;
    let p = &price;
    println!("{p}"); // 350
    println!("{p:p}"); // something like 0x7ffd3a1c: the address itself
}
```

```text
price: i32
┌──────────────┐
│ 350          │◄──┐
└──────────────┘   │
p: &i32            │
┌──────────────┐   │
│ where    ────┼───┘
└──────────────┘
```

(`{:p}` is only for being curious. The number is a different one on every run.)

## How big, and why?

You can ask Rust how many bytes a type takes. The type goes between `::<` and `>`:

```rust
fn main() {
    println!("{}", size_of::<i32>()); // 4
    println!("{}", size_of::<&i32>()); // 8
    println!("{}", size_of::<String>()); // 24
    println!("{}", size_of::<&String>()); // 8
}
```

- **`i32`: 4.** 32 bits are 4 bytes. That's what the name says.
- **`&i32`: 8.** An address has 64 bits on nearly every computer today, so that it can number any
  place in memory. It's bigger than the number it points to!
- **`String`: 24.** Three things of 8 bytes: *where* the letters are, *how many* there are, and *how
  much room* there is before it has to move. The letters themselves are on the heap and don't count,
  so it's 24 for "Tea" and for a whole book.
- **`&String`: 8.** Only the address of those three.

That last one makes two steps to the letters:

```text
r: &String         order: String         heap
┌─────────────┐    ┌─────────────┐       ┌───┬───┬───┐
│ where   ────┼───►│ where   ────┼──────►│ T │ e │ a │
└─────────────┘    │ length  3   │       └───┴───┴───┘
                   │ room    3   │
                   └─────────────┘
```

## So what gets copied?

| You write | Bytes copied | Letters copied |
|---|---|---|
| `let r = &order;` | 8 | no |
| `let yours = order;` (a move) | 24 | no |
| `let yours = order.clone();` | 24 | all of them |

So neither lending nor moving gets slower with a longer text. Only `clone` does.

## What is *not* in there

The 8 bytes hold nothing about who the owner is, whether it's a `&` or a `&mut`, or how long the loan
lasts. The compiler checks all that and then forgets it. In the finished program, a `&i32` and a
`&mut i32` are the same plain address as a C pointer, and just as fast.

> **In Python** every variable is an address, also for numbers, and every object carries its type
> and a count of its users along. An `int` takes 28 bytes there. In Rust you decide what's an
> address: `i32` is the number, `&i32` is where to find it.
