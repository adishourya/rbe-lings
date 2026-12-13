//! Milestone 5, part 1: a spinlock.
//!
//! A global allocator can't use `std::sync::Mutex` to protect its state: it must be built in a
//! `static` with a `const fn`, and whatever it uses must never allocate (that would call the
//! allocator from inside itself). A spinlock is one `AtomicBool`.
//!
//! Lesson: `lessons/25_alloc/06_global_alloc.md`.

// Until the `todo!()` bodies are written, some parameters, fields and imports are unused.
// Delete this line when you're done, so the compiler can warn you again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};

/// A mutual-exclusion lock that waits by spinning instead of sleeping.
pub struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: the lock hands out access to `value` to one thread at a time, so it may be shared
// between threads as long as the value itself may move between them.
unsafe impl<T: Send> Sync for SpinLock<T> {}

/// Proof that the lock is held; gives access to the value and releases the lock when dropped.
pub struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
    /// Makes the guard `Sync` only if `T: Sync`: sharing `&SpinGuard` shares `&T`.
    _marker: PhantomData<&'a mut T>,
}

impl<T> SpinLock<T> {
    pub const fn new(value: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    /// Takes the lock if it is free right now.
    pub fn try_lock(&self) -> Option<SpinGuard<'_, T>> {
        // TODO: one `compare_exchange` from false to true. Which orderings, and why?
        todo!()
    }

    /// Spins until the lock is free, then takes it.
    pub fn lock(&self) -> SpinGuard<'_, T> {
        // TODO: loop on `try_lock`; while it fails, wait with `load` + `std::hint::spin_loop()`.
        todo!()
    }

    /// The value, without locking: `&mut self` proves nobody else holds the lock.
    pub fn get_mut(&mut self) -> &mut T {
        self.value.get_mut()
    }

    pub fn into_inner(self) -> T {
        self.value.into_inner()
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // TODO: an `unsafe` block turning `self.lock.value.get()` into `&T`, with a SAFETY comment.
        todo!()
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // TODO
        todo!()
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        // TODO: release the lock. Which ordering?
        todo!()
    }
}
