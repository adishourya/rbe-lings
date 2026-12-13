# Building MyVec: allocation, push and pop

Everything in this chapter so far comes together in one data structure: a `Vec<T>` written from
scratch. Over the next five exercises you'll build `MyVec<T>` piece by piece. This lesson
covers the core: the struct, growing the buffer, `push`, `pop` and `Drop`.

## The struct and its invariant

```rust,ignore
use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyVec<T> {
    ptr: NonNull<T>,       // covariant, non-null (Option<MyVec<T>> gets a niche)
    cap: usize,            // how many T's the buffer can hold
    len: usize,            // how many are initialised
    _owns: PhantomData<T>, // we own T's: drop check, Send/Sync follow T
}
```

Write the invariant down before writing any method, because every `unsafe` block will lean on
it:

- if `cap == 0`, `ptr` is `NonNull::dangling()` and nothing is allocated;
- otherwise `ptr` was allocated with `Layout::array::<T>(cap)`;
- `len <= cap`, slots `0..len` are initialised, slots `len..cap` are not.

Because of `NonNull`, `MyVec` is not automatically `Send`/`Sync`. It owns its elements outright,
so it may be, exactly when `T` is:

```rust,ignore
unsafe impl<T: Send> Send for MyVec<T> {}
unsafe impl<T: Sync> Sync for MyVec<T> {}
```

## Growing

An empty `MyVec` allocates nothing. The first push allocates room for a few elements; after
that, each time the buffer is full, double it. Doubling makes `push` *amortised* O(1): n pushes
copy at most about 2n elements in total.

```rust,ignore
fn grow(&mut self) {
    let new_cap = if self.cap == 0 { 4 } else { 2 * self.cap };
    let new_layout = Layout::array::<T>(new_cap).expect("capacity overflow");
    let new_ptr = if self.cap == 0 {
        unsafe { alloc::alloc(new_layout) }
    } else {
        let old_layout = Layout::array::<T>(self.cap).unwrap();
        unsafe { alloc::realloc(self.ptr.as_ptr().cast(), old_layout, new_layout.size()) }
    };
    self.ptr = match NonNull::new(new_ptr.cast::<T>()) {
        Some(p) => p,
        None => alloc::handle_alloc_error(new_layout),
    };
    self.cap = new_cap;
}
```

Notice that `realloc` may *move* the elements to a new address. That's fine: Rust values can
always be moved by copying their bytes (there are no move constructors). It's also why a `&T`
into a `Vec` can't survive a `push`: the borrow checker stops you, because `push` takes `&mut
self`.

## Push and pop: moving values in and out

`push` writes into an uninitialised slot, so it must use `ptr::write` (an assignment
`*p = value` would first drop the garbage in that slot). `pop` moves the last element out with
`ptr::read` and shrinks `len` so the vector no longer considers that slot initialised:

```rust,ignore
fn push(&mut self, value: T) {
    if self.len == self.cap {
        self.grow();
    }
    unsafe { self.ptr.as_ptr().add(self.len).write(value) };
    self.len += 1;
}

fn pop(&mut self) -> Option<T> {
    if self.len == 0 {
        return None;
    }
    self.len -= 1;
    Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
}
```

After `pop`, the bytes of the element are still in the buffer, but the invariant says slot
`len` is uninitialised now, so nobody will read or drop them again. Ownership in unsafe code is
bookkeeping: *which* bit of state says who owns each value.

## Drop

Two jobs, in this order: drop the `len` initialised elements, then give the memory back.

```rust,ignore
impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len));
        }
        if self.cap != 0 {
            unsafe { alloc::dealloc(self.ptr.as_ptr().cast(), Layout::array::<T>(self.cap).unwrap()) };
        }
    }
}
```

`drop_in_place` on a slice drops every element, and if one destructor panics it still tries to
drop the rest. (A simpler `while self.pop().is_some() {}` also works, but is slower.) For types
with no destructor at all, like `u32`, `drop_in_place` compiles to nothing.

## Traps

- **Calling `alloc` with size 0** (e.g. `cap == 0`, or a zero-sized `T`): UB. Lesson 8 handles
  zero-sized types; until then `new` refuses them.
- **Updating `len` in the wrong place.** If anything between "write the element" and "bump
  `len`" can panic, you leak; if "shrink `len`" comes after something that can panic, you might
  drop twice. Order the steps so the invariant holds whenever user code (a `Drop`, a `Clone`)
  can run.
- **Forgetting `cap` in the layout.** `dealloc` needs the capacity, not the length.
- **Overflow.** `2 * self.cap` can't realistically overflow (memory runs out first), but the size
  in bytes could on 32-bit targets: that's what `Layout::array`'s `Err` is for.

## See also

- The Rustonomicon: [Implementing Vec](https://doc.rust-lang.org/nomicon/vec/vec.html):
  [Layout](https://doc.rust-lang.org/nomicon/vec/vec-layout.html),
  [Allocating memory](https://doc.rust-lang.org/nomicon/vec/vec-alloc.html),
  [Push and pop](https://doc.rust-lang.org/nomicon/vec/vec-push-pop.html),
  [Deallocating](https://doc.rust-lang.org/nomicon/vec/vec-dealloc.html)
- [`ptr::drop_in_place`](https://doc.rust-lang.org/std/ptr/fn.drop_in_place.html)
- The real thing: [`RawVec`](https://github.com/rust-lang/rust/blob/master/library/alloc/src/raw_vec/mod.rs)
  in the standard library source
