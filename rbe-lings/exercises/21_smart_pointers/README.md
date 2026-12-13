# 21 · Smart Pointers & Concurrency

Beyond the book: writing your own smart pointers, interior mutability, and sharing data between
threads safely, from `Mutex` down to atomics.

Lessons (in `lessons/21_smart_pointers/`, shown by `rbe` before their exercises):

1. [Deref, DerefMut and your own smart pointer](../../lessons/21_smart_pointers/01_deref.md)
2. [Interior mutability: Cell and RefCell](../../lessons/21_smart_pointers/02_cell_refcell.md)
3. [Initialise once: OnceCell, OnceLock and LazyLock](../../lessons/21_smart_pointers/03_once.md)
4. [Rc, Weak, and reference cycles](../../lessons/21_smart_pointers/04_rc_weak.md)
5. [Cow: borrow when you can, own when you must](../../lessons/21_smart_pointers/05_cow.md)
6. [Send and Sync](../../lessons/21_smart_pointers/06_send_sync.md)
7. [Mutex, RwLock and Condvar](../../lessons/21_smart_pointers/07_locks.md)
8. [Atomics and memory ordering](../../lessons/21_smart_pointers/08_atomics.md)
9. [Scoped threads](../../lessons/21_smart_pointers/09_scoped_threads.md)
