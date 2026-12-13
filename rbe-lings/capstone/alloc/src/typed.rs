//! Milestone 2: a typed arena.
//!
//! Like the bump arena, but for one type `T`: it never runs out (it grows by adding chunks), it
//! never moves a value once allocated, and it drops every value when the arena itself is dropped.
//!
//! Lesson: `lessons/25_alloc/03_typed_arena.md`.

// Until the `todo!()` bodies are written, some parameters, fields and imports are unused.
// Delete this line when you're done, so the compiler can warn you again.
#![allow(unused_variables, unused_imports, dead_code)]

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
        // TODO
        todo!()
    }

    /// An arena whose first chunk holds `n` values (at least 1).
    pub fn with_capacity(n: usize) -> Self {
        // TODO: one chunk, `Vec::with_capacity(n.max(1))`.
        todo!()
    }

    /// Moves `value` into the arena; the reference stays valid until the arena is dropped.
    ///
    /// When the current chunk is full (`len() == capacity()`), first pushes a new chunk with
    /// twice the full chunk's capacity. So with `new()` the chunks hold 8, 16, 32, ... values.
    #[allow(clippy::mut_from_ref)]
    pub fn alloc(&self, value: T) -> &mut T {
        // TODO: borrow the chunks, maybe add a chunk, push the value into the last chunk (it
        // must not reallocate!), take a raw pointer to it, and turn that into `&mut T` with an
        // `unsafe` block. Write the SAFETY comment: why may this reference outlive the `RefMut`?
        todo!()
    }

    /// Number of values allocated.
    pub fn len(&self) -> usize {
        // TODO
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Number of chunks (the first one included).
    pub fn chunk_count(&self) -> usize {
        // TODO
        todo!()
    }

    /// All the values, in allocation order. Consumes the arena, so nothing is dropped here.
    pub fn into_vec(self) -> Vec<T> {
        // TODO: `RefCell::into_inner`, then flatten.
        todo!()
    }
}

impl<T> Default for TypedArena<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Dropping: when the arena is dropped, every value must be dropped exactly once, in allocation
// order. Think about whether you need a `Drop` impl for that (the lesson discusses it), and what
// adding one would cost.
