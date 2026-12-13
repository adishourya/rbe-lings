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

// SAFETY: the lock hands out access to the `T` to one thread at a time, so sharing a
// `&SpinLock<T>` is like passing the `T` itself from thread to thread: that needs `T: Send`, and
// nothing more (the same bound as `Mutex<T>: Sync`). Without the bound, a `SpinLock<Rc<_>>`
// would let two threads clone the same `Rc` one after the other on different threads.
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    const fn new(value: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        // Acquire on success: we must see every write the previous holder made before its
        // Release-store in `drop`. On failure we learn nothing, so Relaxed is enough.
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
        SpinGuard { lock: self }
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
        // Release: our writes to the value happen-before the next holder's Acquire. With
        // Relaxed, the next holder could see the flag cleared but stale data.
        self.lock.locked.store(false, Ordering::Release);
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
