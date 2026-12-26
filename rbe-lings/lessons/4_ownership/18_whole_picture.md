# The whole picture

Everything about owning and lending on one page, to come back to.

## Who may do what

| | `String` | `&String` or `&str` | `&mut String` |
|---|---|---|---|
| In words | mine | I may look | I may change it |
| How many at once | one owner | any number | one, and no lookers |
| Cleans up at the end | yes | no | no |
| `let b = a;` | moves | copies the address | moves |
| Take the value out | yes | no, only `clone` | only if you leave another |

For numbers it's the same, except that they can always be copied out.

## What it's made of

| Type | Bytes | What's in it |
|---|---|---|
| `i32` | 4 | the number |
| `&i32`, `&mut i32`, `&String` | 8 | an address |
| `&str`, `&[i32]` | 16 | an address and a length |
| `String` | 24 | an address, a length, and the room |

## Three rules, and the bug each one prevents

1. **One owner, who cleans up.** Otherwise: cleaned up twice, or never.
2. **Many lookers, or one changer.** Otherwise: something changes or moves while you're looking.
3. **No loan outlives the owner.** Otherwise: the address of something that's gone.

C has the same three rules! They're in every good book about C. But there you have to keep them
yourself, in every line, every day. In Rust the compiler checks them.

## What should my function ask for?

- It only reads: `&str`, `&[i32]`, or `&` something. For a single number just `i32`: it's smaller than
  its address.
- It changes something of the caller's: `&mut`.
- It keeps the value, or uses it up: the value itself, `String`.

And give back: a `String` for something new, a `&str` for a part of what came in.

## When the compiler says no

- **borrow of moved value**: you gave it away. Lend it with `&` instead.
- **cannot borrow as mutable because it is also borrowed as immutable**: somebody is still looking.
  Move their last use up, before the change.
- **cannot move out of ... behind a shared reference**: it's only lent. Look at it, or `clone`.
- **expected `i32`, found `&i32`**: you have the address. Go there with `*`.
- **cannot return reference to local variable**: it ends here. Give back the value itself.

If you're stuck, don't try `&` and `*` at random. Say what you *have* and what's *wanted*, as in the
table on the page about lending on.
