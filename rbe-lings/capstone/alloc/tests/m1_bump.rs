//! Milestone 1: BumpArena. Run: `cargo test -p rbe-alloc --test m1_bump`

use rbe_alloc::BumpArena;
use std::alloc::Layout;
use std::ptr::NonNull;

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

fn is_aligned(p: NonNull<u8>, align: usize) -> bool {
    p.as_ptr().addr().is_multiple_of(align)
}

#[test]
fn starts_empty() {
    let arena = BumpArena::new(1024);
    assert_eq!(arena.capacity(), 1024);
    assert_eq!(arena.used(), 0);
    assert_eq!(arena.remaining(), 1024);
}

#[test]
fn bumps_by_size() {
    let arena = BumpArena::new(1024);
    let a = arena.alloc(layout(10, 1)).unwrap();
    assert_eq!(arena.used(), 10);
    let b = arena.alloc(layout(5, 1)).unwrap();
    assert_eq!(arena.used(), 15);
    assert_eq!(arena.remaining(), 1024 - 15);
    // Byte-aligned blocks are packed back to back.
    assert_eq!(b.as_ptr().addr() - a.as_ptr().addr(), 10);
}

#[test]
fn pads_for_alignment() {
    // The buffer starts 16-aligned, so after 1 byte an 8-aligned block needs 7 bytes of padding.
    let arena = BumpArena::new(1024);
    arena.alloc(layout(1, 1)).unwrap();
    let p = arena.alloc(layout(8, 8)).unwrap();
    assert!(is_aligned(p, 8));
    assert_eq!(arena.used(), 16, "1 byte + 7 padding + 8 bytes");
    arena.alloc(layout(1, 1)).unwrap();
    let q = arena.alloc(layout(4, 4)).unwrap();
    assert!(is_aligned(q, 4));
    assert_eq!(arena.used(), 24);
}

#[test]
fn honours_alignments_bigger_than_the_buffer() {
    // The buffer is only guaranteed 16-aligned: alignment must be computed on the address.
    let arena = BumpArena::new(64 * 1024);
    for align in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096] {
        arena.alloc(layout(3, 1)).unwrap();
        let p = arena.alloc(layout(align, align)).unwrap();
        assert!(is_aligned(p, align), "align {align}: got {:p}", p);
    }
}

#[test]
fn exhaustion_returns_none_and_changes_nothing() {
    let arena = BumpArena::new(64);
    assert!(arena.alloc(layout(65, 1)).is_none());
    assert_eq!(arena.used(), 0);
    arena.alloc(layout(60, 1)).unwrap();
    assert!(
        arena.alloc(layout(8, 8)).is_none(),
        "4 bytes left, but padding needs more"
    );
    assert_eq!(arena.used(), 60, "a failed alloc must not move the offset");
    let last = arena.alloc(layout(4, 4)).unwrap();
    assert!(is_aligned(last, 4));
    assert_eq!(arena.used(), 64);
    assert_eq!(arena.remaining(), 0);
    assert!(arena.alloc(layout(1, 1)).is_none());
}

#[test]
fn exactly_full_is_fine() {
    let arena = BumpArena::new(128);
    assert!(arena.alloc(layout(128, 16)).is_some());
    assert_eq!(arena.remaining(), 0);
}

#[test]
fn huge_requests_do_not_overflow() {
    let arena = BumpArena::new(64);
    arena.alloc(layout(1, 1)).unwrap();
    let big = Layout::from_size_align(isize::MAX as usize - 15, 16).unwrap();
    assert!(arena.alloc(big).is_none());
    assert!(arena.alloc(layout(1, 1 << 40)).is_none());
    assert_eq!(arena.used(), 1);
}

#[test]
fn zero_sized_allocations() {
    let arena = BumpArena::new(64);
    let p = arena.alloc(layout(0, 8)).unwrap();
    assert!(is_aligned(p, 8));
    let empty = BumpArena::new(0);
    assert_eq!(empty.capacity(), 0);
    assert!(empty.alloc(layout(0, 1)).is_some());
    assert!(empty.alloc(layout(1, 1)).is_none());
}

#[test]
fn blocks_do_not_overlap() {
    let arena = BumpArena::new(16 * 1024);
    let mut blocks = Vec::new();
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for tag in 0..200u32 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let size = (seed % 40) as usize;
        let align = 1usize << ((seed >> 32) % 6);
        let Some(p) = arena.alloc(layout(size, align)) else {
            break;
        };
        assert!(is_aligned(p, align));
        // SAFETY: the block is `size` bytes we own.
        unsafe { p.as_ptr().write_bytes(tag as u8, size) };
        blocks.push((p, size, tag as u8));
    }
    assert!(blocks.len() > 100);
    for w in blocks.windows(2) {
        let (a, asz, _) = w[0];
        let (b, _, _) = w[1];
        assert!(
            a.as_ptr().addr() + asz <= b.as_ptr().addr(),
            "blocks overlap or go backwards"
        );
    }
    for (p, size, tag) in blocks {
        // SAFETY: still our bytes; nothing else wrote them.
        let bytes = unsafe { std::slice::from_raw_parts(p.as_ptr(), size) };
        assert!(
            bytes.iter().all(|&b| b == tag),
            "a later allocation overwrote block {tag}"
        );
    }
}

#[test]
fn values_coexist() {
    let arena = BumpArena::new(1024);
    let a: &mut u64 = arena.alloc_value(1).unwrap();
    let b: &mut [u8; 3] = arena.alloc_value([7, 7, 7]).unwrap();
    let c: &mut u32 = arena.alloc_value(3).unwrap();
    *a += 10;
    b[1] = 0;
    *c *= 5;
    assert_eq!((*a, *b, *c), (11, [7, 0, 7], 15));
    assert_eq!((a as *mut u64).addr() % 8, 0);
    assert_eq!((c as *mut u32).addr() % 4, 0);
    let unit: &mut () = arena.alloc_value(()).unwrap();
    *unit = ();
}

#[test]
fn alloc_value_reports_full() {
    let arena = BumpArena::new(8);
    assert!(arena.alloc_value(1u64).is_some());
    assert!(arena.alloc_value(1u8).is_none());
}

#[test]
fn slices_are_copied() {
    let arena = BumpArena::new(1024);
    let src = [1u32, 2, 3, 4, 5];
    let copy = arena.alloc_slice_copy(&src).unwrap();
    copy[0] = 100;
    assert_eq!(copy, &[100, 2, 3, 4, 5]);
    assert_eq!(src[0], 1);
    assert_eq!(copy.as_ptr().addr() % 4, 0);
    let text = arena.alloc_slice_copy(b"hello").unwrap();
    assert_eq!(text, b"hello");
    let none: &mut [u64] = arena.alloc_slice_copy(&[]).unwrap();
    assert!(none.is_empty());
    assert!(arena.alloc_slice_copy(&[0u8; 2000]).is_none());
}

#[test]
fn reset_starts_over() {
    let mut arena = BumpArena::new(256);
    let first = arena.alloc(layout(32, 8)).unwrap();
    arena.alloc(layout(100, 4)).unwrap();
    assert!(arena.used() >= 132);
    arena.reset();
    assert_eq!(arena.used(), 0);
    assert_eq!(arena.remaining(), 256);
    let again = arena.alloc(layout(32, 8)).unwrap();
    assert_eq!(
        first, again,
        "after reset the first block is handed out again"
    );
    // The whole buffer is available again.
    arena.reset();
    assert!(arena.alloc(layout(256, 1)).is_some());
}
