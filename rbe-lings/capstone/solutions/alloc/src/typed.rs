//! Milestone 2: a typed arena.
//!
//! Like the bump arena, but for one type `T`: it never runs out (it grows by adding chunks), it
//! never moves a value once allocated, and it drops every value when the arena itself is dropped.

use std::cell::RefCell;

/// Capacity of the first chunk made by [`TypedArena::new`].
pub const FIRST_CHUNK: usize = 8;

/// An arena of `T`s. `alloc(&self, value)` returns `&mut T` that lives as long as the arena.
pub struct TypedArena<T> {
    /// Every chunk is a `Vec` that is never pushed past its capacity, so it never reallocates and
    /// the values in it never move. The last chunk is the one being filled; there is always one.
    chunks: RefCell<Vec<Vec<T>>>,
}

impl<T> TypedArena<T> {
    /// An arena whose first chunk holds [`FIRST_CHUNK`] values.
    pub fn new() -> Self {
        Self::with_capacity(FIRST_CHUNK)
    }

    /// An arena whose first chunk holds `n` values (at least 1).
    pub fn with_capacity(n: usize) -> Self {
        TypedArena {
            chunks: RefCell::new(vec![Vec::with_capacity(n.max(1))]),
        }
    }

    /// Moves `value` into the arena; the reference stays valid until the arena is dropped.
    ///
    /// When the current chunk is full, starts a new chunk with twice its capacity.
    // Every call returns a reference to a different slot, and slots never move, so handing out
    // `&mut T` from `&self` can't create aliasing `&mut`s.
    #[allow(clippy::mut_from_ref)]
    pub fn alloc(&self, value: T) -> &mut T {
        let mut chunks = self.chunks.borrow_mut();
        let last = chunks.last().expect("there is always a chunk");
        if last.len() == last.capacity() {
            let cap = last.capacity().checked_mul(2).expect("capacity overflow");
            chunks.push(Vec::with_capacity(cap));
        }
        let chunk = chunks.last_mut().expect("there is always a chunk");
        // Never reallocates: we just checked that len < capacity.
        chunk.push(value);
        let slot: *mut T = chunk.last_mut().expect("just pushed");
        // SAFETY: the slot's buffer is never reallocated or freed before the arena is dropped,
        // which needs every borrow of `self` (and so of the slot) to have ended. No other
        // reference to this slot exists: each slot is handed out once. Pushing more values into
        // the chunk writes only *other* slots, through the Vec's raw pointer.
        unsafe { &mut *slot }
    }

    /// Number of values allocated.
    pub fn len(&self) -> usize {
        self.chunks.borrow().iter().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Number of chunks (the first one included).
    pub fn chunk_count(&self) -> usize {
        self.chunks.borrow().len()
    }

    /// All the values, in allocation order. Consumes the arena, so nothing is dropped here.
    pub fn into_vec(self) -> Vec<T> {
        self.chunks.into_inner().into_iter().flatten().collect()
    }
}

impl<T> Default for TypedArena<T> {
    fn default() -> Self {
        Self::new()
    }
}

// No `Drop` impl: dropping the `Vec<Vec<T>>` drops every value, chunk by chunk, in allocation
// order. Leaving it out also lets values borrow each other (cycles through `Cell<Option<&T>>`),
// because `Vec`'s own drop promises not to look at its elements' borrows (`#[may_dangle]`).
