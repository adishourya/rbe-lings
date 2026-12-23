# MyVec as a slice: Deref, insert, remove, IntoIter

A `MyVec` that can only `push` and `pop` isn't much use. The real `Vec` gets almost all of its
API for free from one trick, and then adds a few operations that move elements around inside
the buffer.

## `Deref<Target = [T]>`: inherit the whole slice API

Slots `0..len` are initialised and contiguous, which is exactly what a slice is. So `MyVec`
derefs to `[T]`:

```rust,ignore
impl<T> Deref for MyVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> DerefMut for MyVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}
```

Now `v.len()`, `v[i]`, `v.iter()`, `v.sort()`, `v.contains(..)`, `&v[1..3]` and passing `&v`
to a function taking `&[T]` all work (chapter 17, lesson 1). `from_raw_parts` requires a
non-null, aligned pointer even for an empty slice; `NonNull::dangling()` is both, which is
another reason to use it instead of null for an empty vector.

## `insert` and `remove`: shifting with `ptr::copy`

To insert at `index`, every element from `index` on moves one slot right. The source and
destination ranges overlap, so it must be `ptr::copy` (memmove), not `copy_nonoverlapping`:

```text
before:  [a][b][c][d][ ]     insert X at 1
copy:    [a][b][b][c][d]     slots 1..4 copied to 2..5 (slot 1 is now a stale copy of b)
write:   [a][X][b][c][d]     ptr::write (NOT assignment: don't drop the stale b!)
```

```rust,ignore
fn insert(&mut self, index: usize, value: T) {
    assert!(index <= self.len, "insert index out of bounds");
    if self.len == self.cap {
        self.grow();
    }
    unsafe {
        let p = self.ptr.as_ptr().add(index);
        ptr::copy(p, p.add(1), self.len - index);
        p.write(value);
    }
    self.len += 1;
}
```

`remove` is the mirror image: `read` the element out first (now the slot is logically empty),
then `copy` the tail one slot left over it, then shrink `len`. The bounds checks are not
optional: `insert` and `remove` are safe functions, and an out-of-range index would make them
write outside the buffer.

## `IntoIter`: consuming the vector

`for x in v` calls `IntoIterator::into_iter(v)`, which should hand out the elements *by
value*. The iterator takes over the vector's buffer:

```rust,ignore
struct IntoIter<T> {
    buf: NonNull<T>,
    cap: usize,
    start: usize, // slots start..end are still initialised and owned by the iterator
    end: usize,
    _owns: PhantomData<T>,
}
```

The subtle part is the handover. `into_iter(self)` takes the `MyVec` by value, and at the end
of the function `self` would be dropped: its `Drop` would drop the elements and free the
buffer, leaving the iterator with dangling memory. Wrap it in `ManuallyDrop` to switch its
destructor off:

```rust,ignore
fn into_iter(self) -> IntoIter<T> {
    let vec = std::mem::ManuallyDrop::new(self);
    IntoIter { buf: vec.ptr, cap: vec.cap, start: 0, end: vec.len, _owns: PhantomData }
}
```

(`std::mem::forget(self)` after copying the fields works too; `ManuallyDrop` is preferred
because nothing can panic between "take the fields" and "forget".)

`next` reads slot `start` and bumps it; `next_back` decrements `end` and reads slot `end`. Both
transfer ownership of one element to the caller, and the `start..end` window records which
elements the iterator still owns. Its `Drop` drops exactly that window and frees the buffer:
a half-consumed iterator must neither leak the rest nor double-drop the ones already taken.

Using indices rather than two moving pointers (which is what std does) keeps the code simple and,
as lesson 8 shows, makes zero-sized types work without special cases.

## Traps

- **Assignment instead of `write`** after a `copy` drops the stale duplicate, which is still
  owned by its new slot: a double drop.
- **`copy_nonoverlapping` for a shift** is UB whenever more than one element moves.
- **Calling a slice method through `Deref` inside `MyVec`'s own unsafe code** creates a
  `&[T]`/`&mut [T]` over the elements, which (by the aliasing rules) can invalidate raw pointers
  you derived earlier. Inside the implementation, stick to `self.ptr`.
- **Forgetting `ManuallyDrop`** in `into_iter` compiles fine and is a use-after-free.

## See also

- The Rustonomicon: [Deref](https://doc.rust-lang.org/nomicon/vec/vec-deref.html),
  [Insert and remove](https://doc.rust-lang.org/nomicon/vec/vec-insert-remove.html),
  [IntoIter](https://doc.rust-lang.org/nomicon/vec/vec-into-iter.html)
- [`std::mem::ManuallyDrop`](https://doc.rust-lang.org/std/mem/struct.ManuallyDrop.html)
- [`slice::from_raw_parts`](https://doc.rust-lang.org/std/slice/fn.from_raw_parts.html)
  (read its safety section in full)
