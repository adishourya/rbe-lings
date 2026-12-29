// GOAL
//   Practise building a lock: an `AtomicBool` with Acquire on lock and Release on unlock, an
//   `UnsafeCell` for the protected data, a guard that unlocks on `Drop`, and `unsafe impl Sync`.
//
// DO
//   1. `SpinLock<T>` is not `Sync` (because `UnsafeCell` isn't), so the tests can't share it
//      between threads. Add the `unsafe impl` that makes it `Sync`, with the right bound on `T`
//      and a `// SAFETY:` comment.
//   2. Fill in `lock`: spin until you flip `locked` from false to true. Pick the orderings.
//   3. Fill in `Drop for SpinGuard`: unlock, with the ordering that publishes our writes.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   [0, 1, 2]
//
// `rbe` also runs the tests at the bottom of this file.

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> SpinLock<T> {
    const fn new(value: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        todo!()
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: a guard exists only while we hold the lock, so no one else can access the value.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as above; and `&mut self` means this is the only access through this guard.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        todo!()
    }
}

fn main() {
    let lock = SpinLock::new(Vec::new());
    thread::scope(|s| {
        for t in 0..3 {
            let lock = &lock;
            s.spawn(move || lock.lock().push(t));
        }
    });
    let mut v = lock.lock().clone();
    v.sort();
    println!("{v:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes() {
        // A plain `u64` and a `Vec`, updated by 4 threads: only correct if the lock really
        // excludes and really publishes each holder's writes to the next.
        let lock = SpinLock::new((0u64, Vec::new()));
        thread::scope(|s| {
            for t in 0..4 {
                let lock = &lock;
                s.spawn(move || {
                    for i in 0..2000 {
                        let mut g = lock.lock();
                        g.0 += 1;
                        if i % 500 == 0 {
                            g.1.push(t);
                        }
                    }
                });
            }
        });
        let g = lock.lock();
        assert_eq!(g.0, 8000);
        assert_eq!(g.1.len(), 16);
    }

    #[test]
    fn unlocks_on_drop() {
        let lock = SpinLock::new(1);
        *lock.lock() += 1;
        {
            let mut g = lock.lock();
            *g *= 10;
        }
        assert_eq!(*lock.lock(), 20);
        assert!(!lock.locked.load(Ordering::Relaxed));
    }

    #[test]
    fn is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<SpinLock<Vec<String>>>();
    }
}
