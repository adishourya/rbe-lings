# All of Rust's pointers

You'll meet more pointers than `&` later. They all fit the same three questions: **what's in it, who
cleans up, and what does `let b = a;` do?**

| Type | What's in it | Bytes | Who cleans up | `let b = a;` |
|---|---|---|---|---|
| `&T` | an address | 8 | the owner | copies it |
| `&mut T` | an address | 8 | the owner | moves it |
| `&str`, `&[T]` | address, length | 16 | the owner | copies it |
| `String` | address, length, room | 24 | itself | moves it |
| `Box<T>` | an address | 8 | itself | moves it |
| `Rc<T>` | an address | 8 | the last one | moves it |
| `*const T` | an address | 8 | nobody knows | copies it |

`T` stands for any type. The last line is a **raw pointer**, the kind that C has.

The bytes are nearly always the same. What differs is what the compiler *knows* about them.

## The two new ones

You don't need them yet. Just see how they fit in:

```rust
use std::rc::Rc;

fn main() {
    // Box: one owner of something on the heap.
    let a = Box::new(350);
    let before = format!("{a:p}");
    let b = a; // moves 8 bytes, like a String moves its 24
    println!("{} {}", b, before == format!("{b:p}")); // 350 true

    // Rc: several owners of the same thing.
    let mine = Rc::new(String::from("Tea"));
    let yours = Rc::clone(&mine); // one more address, no letters
    println!("{} {}", yours, Rc::ptr_eq(&mine, &yours)); // Tea true
}
```

- **`Box`** is a `String` without the length and room: it owns *one* thing on the heap, of any type.
  Chapter 14 shows when you need that.
- **`Rc`** counts its owners, and the last one cleans up. That's how all of Python works. It's in
  chapter 14 as well.
- **Raw pointers** promise nothing: they may be empty, or out of date. You can make one anywhere, but
  going there needs `unsafe`. That's chapter 16.

## Which one do I take?

1. Can the value simply be in a variable? Then you need no pointer.
2. Does somebody only look at it, or change it for a moment? `&` or `&mut`.
3. Is it a part of a text or a list? `&str`, `&[T]`.
4. Must it be on the heap, with one owner? `Box`. For text it's `String`.
5. Can nobody say who'll be the last to need it? `Rc`.

Most programs get by with the first three nearly everywhere.
