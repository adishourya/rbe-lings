# 22 · Unsafe & Raw Memory

Beyond the book: what `unsafe` code promises, raw pointers, manual allocation, variance and
`PhantomData`, then a `Vec<T>` built from scratch and tested for leaks and double drops.

Lessons (in `lessons/22_unsafe_memory/`, shown by `rbe` before their exercises):

1. [What `unsafe` promises](../../lessons/22_unsafe_memory/01_unsafe_contract.md)
2. [Raw pointers in depth](../../lessons/22_unsafe_memory/02_raw_pointers.md)
3. [NonNull and MaybeUninit](../../lessons/22_unsafe_memory/03_nonnull_maybeuninit.md)
4. [Allocating by hand: `std::alloc` and `Layout`](../../lessons/22_unsafe_memory/04_alloc_layout.md)
5. [Variance, PhantomData and drop check](../../lessons/22_unsafe_memory/05_variance_phantom.md)
6. [Building MyVec: allocation, push and pop](../../lessons/22_unsafe_memory/06_myvec.md)
7. [MyVec as a slice: Deref, insert, remove, IntoIter](../../lessons/22_unsafe_memory/07_myvec_slice_iter.md)
8. [Zero-sized types](../../lessons/22_unsafe_memory/08_zst.md)
9. [Testing unsafe code with Miri](../../lessons/22_unsafe_memory/09_miri.md)
