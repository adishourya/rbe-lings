//! Milestone 3: SizeClasses. Run: `cargo test -p rbe-alloc --test m3_size_classes`

use rbe_alloc::{MAX_SMALL, SIZE_CLASSES, SizeClasses, size_class};
use std::alloc::Layout;
use std::ptr::NonNull;

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

/// xorshift64: a tiny deterministic PRNG, so every run does the same operations.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[test]
fn classes_round_up() {
    assert_eq!(size_class(layout(0, 1)), Some(0));
    assert_eq!(size_class(layout(1, 1)), Some(0));
    assert_eq!(size_class(layout(16, 1)), Some(0));
    assert_eq!(size_class(layout(17, 1)), Some(1));
    assert_eq!(size_class(layout(24, 8)), Some(1));
    assert_eq!(size_class(layout(100, 4)), Some(3));
    assert_eq!(size_class(layout(1024, 1)), Some(6));
    assert_eq!(size_class(layout(2048, 1)), Some(7));
    assert_eq!(size_class(layout(2049, 1)), None);
}

#[test]
fn alignment_picks_the_class_too() {
    assert_eq!(
        size_class(layout(8, 64)),
        Some(2),
        "a 64-aligned block needs the 64 class"
    );
    assert_eq!(size_class(layout(1, 2048)), Some(7));
    assert_eq!(size_class(layout(1, 4096)), None);
}

#[test]
fn new_is_empty() {
    let heap = SizeClasses::new(64 * 1024);
    assert_eq!(heap.capacity(), 64 * 1024);
    assert_eq!(heap.carved(), 0);
    for c in 0..SIZE_CLASSES.len() {
        assert_eq!(heap.free_blocks(c), 0);
    }
}

#[test]
fn blocks_are_aligned_to_their_class() {
    let mut heap = SizeClasses::new(64 * 1024);
    for (c, &size) in SIZE_CLASSES.iter().enumerate() {
        for _ in 0..3 {
            let p = heap.alloc(layout(size - size / 4, 1)).unwrap();
            assert_eq!(p.as_ptr().addr() % size, 0, "class {c}");
            assert!(heap.contains(p.as_ptr()));
        }
    }
    let p = heap.alloc(layout(1, 512)).unwrap();
    assert_eq!(p.as_ptr().addr() % 512, 0);
}

#[test]
fn carving_follows_the_bump_rule() {
    let mut heap = SizeClasses::new(64 * 1024);
    heap.alloc(layout(10, 1)).unwrap();
    assert_eq!(heap.carved(), 16);
    heap.alloc(layout(60, 1)).unwrap();
    assert_eq!(
        heap.carved(),
        64 + 64,
        "rounded up to a multiple of 64, then 64 bytes"
    );
    heap.alloc(layout(1, 1)).unwrap();
    assert_eq!(heap.carved(), 144);
}

#[test]
fn too_big_is_none() {
    let mut heap = SizeClasses::new(64 * 1024);
    assert!(heap.alloc(layout(MAX_SMALL + 1, 1)).is_none());
    assert!(heap.alloc(layout(8, 4096)).is_none());
    assert_eq!(heap.carved(), 0);
}

#[test]
fn freed_blocks_are_reused_lifo() {
    let mut heap = SizeClasses::new(64 * 1024);
    let a = heap.alloc(layout(40, 8)).unwrap();
    let b = heap.alloc(layout(40, 8)).unwrap();
    let carved = heap.carved();
    unsafe {
        heap.dealloc(a, layout(40, 8));
        heap.dealloc(b, layout(40, 8));
    }
    assert_eq!(heap.free_blocks(2), 2);
    // Any layout of the same class may take a freed block.
    assert_eq!(
        heap.alloc(layout(64, 1)),
        Some(b),
        "last freed, first reused"
    );
    assert_eq!(heap.alloc(layout(33, 32)), Some(a));
    assert_eq!(heap.free_blocks(2), 0);
    assert_eq!(heap.carved(), carved, "reuse doesn't carve");
    // Other classes don't take it.
    unsafe { heap.dealloc(a, layout(64, 1)) };
    let c = heap.alloc(layout(16, 1)).unwrap();
    assert_ne!(c, a);
    assert_eq!(heap.free_blocks(2), 1);
}

#[test]
fn steady_state_does_not_grow() {
    let mut heap = SizeClasses::new(256 * 1024);
    let l = layout(100, 8);
    let mut blocks: Vec<NonNull<u8>> = (0..100).map(|_| heap.alloc(l).unwrap()).collect();
    let carved = heap.carved();
    for _ in 0..10 {
        for p in blocks.drain(..) {
            unsafe { heap.dealloc(p, l) };
        }
        assert_eq!(heap.free_blocks(3), 100);
        blocks.extend((0..100).map(|_| heap.alloc(l).unwrap()));
        assert_eq!(heap.carved(), carved);
    }
}

#[test]
fn exhaustion_and_recovery() {
    let mut heap = SizeClasses::new(4096);
    let a = heap.alloc(layout(2048, 1)).unwrap();
    let _b = heap.alloc(layout(2000, 1)).unwrap();
    assert!(heap.alloc(layout(1500, 1)).is_none());
    assert!(heap.alloc(layout(1, 1)).is_none(), "nothing left to carve");
    unsafe { heap.dealloc(a, layout(2048, 1)) };
    assert_eq!(heap.alloc(layout(1500, 1)), Some(a));
    let empty = SizeClasses::new(0);
    let mut empty = empty;
    assert!(empty.alloc(layout(1, 1)).is_none());
}

/// Random allocs and frees checked against a model: every live block is aligned, inside the
/// region, and keeps the bytes written into it until it is freed (so blocks never overlap).
#[test]
fn randomized_against_a_model() {
    let mut heap = SizeClasses::new(1 << 20);
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut live: Vec<(NonNull<u8>, Layout, u8)> = Vec::new();
    let mut tag = 0u8;
    for step in 0..20_000 {
        if live.is_empty() || rng.below(10) < 6 {
            let size = rng.below(MAX_SMALL + 1);
            let align = 1usize << rng.below(8);
            let l = layout(size, align);
            let Some(p) = heap.alloc(l) else { continue };
            assert_eq!(p.as_ptr().addr() % align, 0, "step {step}");
            assert!(heap.contains(p.as_ptr()));
            assert!(size == 0 || heap.contains(p.as_ptr().wrapping_add(size - 1)));
            tag = tag.wrapping_add(1);
            unsafe { p.as_ptr().write_bytes(tag, size) };
            live.push((p, l, tag));
        } else {
            let (p, l, t) = live.swap_remove(rng.below(live.len()));
            let bytes = unsafe { std::slice::from_raw_parts(p.as_ptr(), l.size()) };
            assert!(
                bytes.iter().all(|&b| b == t),
                "step {step}: block overwritten"
            );
            unsafe { heap.dealloc(p, l) };
        }
    }
    // No two live blocks overlap.
    let mut ranges: Vec<(usize, usize)> = live
        .iter()
        .map(|(p, l, _)| (p.as_ptr().addr(), l.size().max(1)))
        .collect();
    ranges.sort();
    for w in ranges.windows(2) {
        assert!(w[0].0 + w[0].1 <= w[1].0, "overlapping blocks");
    }
    for (p, l, t) in &live {
        let bytes = unsafe { std::slice::from_raw_parts(p.as_ptr(), l.size()) };
        assert!(bytes.iter().all(|b| b == t));
    }
    // Free everything: every block lands on a free list, and nothing new is carved after.
    let carved = heap.carved();
    let n = live.len();
    for (p, l, _) in live.drain(..) {
        unsafe { heap.dealloc(p, l) };
    }
    let free: usize = (0..SIZE_CLASSES.len()).map(|c| heap.free_blocks(c)).sum();
    assert!(free >= n);
    for _ in 0..n.min(50) {
        heap.alloc(layout(16, 1));
    }
    assert!(heap.carved() == carved || heap.free_blocks(0) == 0);
}
