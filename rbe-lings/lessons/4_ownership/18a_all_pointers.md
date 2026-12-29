# All of Rust's pointers

Later you'll meet more pointers than `&`. For each one you can ask the same three questions: **what does it
store, who frees the data, and what does `let b = a;` do?**

| Type | It stores | Bytes | Who frees the data | `let b = a;` |
|---|---|---|---|---|
| `&T` | an address | 8 | the owner | copies it |
| `&mut T` | an address | 8 | the owner | moves it |
| `&str`, `&[T]` | address, length | 16 | the owner | copies it |
| `String` | address, length, capacity | 24 | it does | moves it |
| `Box<T>` | an address | 8 | it does | moves it |
| `Rc<T>` | an address | 8 | the last `Rc` | moves it |
| `*const T` | an address | 8 | you have to know | copies it |

`T` stands for any type. The address in each of them is its **data address**. The last line is a
**raw pointer**, like the ones in C.

So in memory they're all much alike. The difference is in what the compiler *knows* about them, and what
it allows.

## The two new ones

You don't need these yet. Just see how they fit in:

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
    let yours = Rc::clone(&mine); // copies the address, not the letters
    println!("{} {}", yours, Rc::ptr_eq(&mine, &yours)); // Tea true
}
```

- **`Box`** owns *one* value on the heap, of any type. It's like a `String` without length and capacity.
  Chapter 14 shows when you need it.
- **`Rc`** lets one value have several owners. It counts them, and when the last one is dropped, the value
  is freed. Python does this for every value. `Rc` is in chapter 14, too.
- **Raw pointers** have no guarantees: one can be null, or point to freed memory. You can make one
  anywhere, but to follow it you need `unsafe`. That's in chapter 16.

## Which one do I need?

1. Can the value simply be in a variable? Then you don't need a pointer.
2. Does a function only read it, or change it during the call? `&` or `&mut`.
3. Is it a part of a text or a list? `&str` or `&[T]`.
4. Does it have to be on the heap, with one owner? `Box`. For text, `String`.
5. Does it need several owners, and you can't say which one is dropped last? `Rc`.

Most programs mostly need the first three.
