//! Milestone 4: FirstFit. Run: `cargo test -p rbe-alloc --test m4_first_fit`

use rbe_alloc::{FirstFit, MIN_ALIGN, block_size};
use std::alloc::Layout;
use std::ptr::NonNull;

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

fn addr(p: NonNull<u8>) -> usize {
    p.as_ptr().addr()
}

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

fn fill(p: NonNull<u8>, len: usize, byte: u8) {
    unsafe { p.as_ptr().write_bytes(byte, len) }
}

fn check(p: NonNull<u8>, len: usize, byte: u8) -> bool {
    unsafe { std::slice::from_raw_parts(p.as_ptr(), len) }
        .iter()
        .all(|&b| b == byte)
}

#[test]
fn block_size_rounds_to_16() {
    assert_eq!(MIN_ALIGN, 16);
    assert_eq!(block_size(0), Some(16));
    assert_eq!(block_size(1), Some(16));
    assert_eq!(block_size(16), Some(16));
    assert_eq!(block_size(17), Some(32));
    assert_eq!(block_size(usize::MAX), None);
}

#[test]
fn starts_as_one_free_block() {
    let heap = FirstFit::new(4096);
    assert_eq!(heap.capacity(), 4096);
    assert_eq!(heap.free_bytes(), 4096);
    assert_eq!(heap.free_block_count(), 1);
    assert_eq!(heap.largest_free_block(), 4096);
    let odd = FirstFit::new(1000);
    assert_eq!(odd.capacity(), 992, "rounded down to a multiple of 16");
    assert_eq!(odd.free_bytes(), 992);
    let empty = FirstFit::new(10);
    assert_eq!(empty.capacity(), 0);
    assert_eq!(empty.free_block_count(), 0);
}

#[test]
fn alloc_splits_off_the_rest() {
    let mut heap = FirstFit::new(4096);
    let p = heap.alloc(layout(100, 8)).unwrap();
    assert_eq!(addr(p) % 16, 0);
    assert!(heap.contains(p.as_ptr()));
    assert_eq!(heap.free_bytes(), 4096 - 112);
    assert_eq!(heap.free_block_count(), 1);
    let q = heap.alloc(layout(1, 1)).unwrap();
    assert_eq!(addr(q), addr(p) + 112, "first fit takes the lowest address");
    assert_eq!(heap.free_bytes(), 4096 - 128);
}

#[test]
fn exact_fit_and_exhaustion() {
    let mut heap = FirstFit::new(1024);
    let p = heap.alloc(layout(1024, 16)).unwrap();
    assert_eq!(heap.free_bytes(), 0);
    assert_eq!(heap.free_block_count(), 0);
    assert!(heap.alloc(layout(1, 1)).is_none());
    unsafe { heap.dealloc(p, layout(1024, 16)) };
    assert_eq!(heap.free_bytes(), 1024);
    assert!(heap.alloc(layout(1025, 1)).is_none());
    assert_eq!(heap.free_bytes(), 1024, "a failed alloc changes nothing");
}

#[test]
fn coalesces_with_both_neighbours() {
    let mut heap = FirstFit::new(4096);
    let l = layout(256, 16);
    let a = heap.alloc(l).unwrap();
    let b = heap.alloc(l).unwrap();
    let c = heap.alloc(l).unwrap();
    let d = heap.alloc(l).unwrap();
    assert_eq!(heap.free_block_count(), 1);
    unsafe { heap.dealloc(b, l) };
    assert_eq!(heap.free_block_count(), 2, "hole at b + tail");
    unsafe { heap.dealloc(d, l) };
    assert_eq!(heap.free_block_count(), 2, "d merges with the tail");
    unsafe { heap.dealloc(a, l) };
    assert_eq!(heap.free_block_count(), 2, "a merges with b");
    assert_eq!(heap.largest_free_block(), 4096 - 3 * 256);
    unsafe { heap.dealloc(c, l) };
    assert_eq!(heap.free_block_count(), 1, "c joins everything");
    assert_eq!(heap.free_bytes(), 4096);
    assert_eq!(heap.largest_free_block(), 4096);
}

#[test]
fn first_fit_reuses_the_lowest_hole() {
    let mut heap = FirstFit::new(4096);
    let l = layout(64, 16);
    let a = heap.alloc(l).unwrap();
    let _b = heap.alloc(l).unwrap();
    let c = heap.alloc(l).unwrap();
    let _d = heap.alloc(l).unwrap();
    unsafe {
        heap.dealloc(c, l);
        heap.dealloc(a, l);
    }
    let x = heap.alloc(layout(32, 1)).unwrap();
    assert_eq!(x, a, "the lowest free block that fits");
    let y = heap.alloc(layout(32, 1)).unwrap();
    assert_eq!(addr(y), addr(a) + 32, "the rest of a's hole");
    let z = heap.alloc(layout(64, 1)).unwrap();
    assert_eq!(z, c);
}

#[test]
fn big_alignments_split_the_front() {
    let mut heap = FirstFit::new(64 * 1024);
    let small = heap.alloc(layout(16, 16)).unwrap();
    for align in [32, 64, 256, 1024, 4096] {
        let p = heap.alloc(layout(48, align)).unwrap();
        assert_eq!(addr(p) % align, 0, "align {align}");
        fill(p, 48, 0xAB);
        unsafe { heap.dealloc(p, layout(48, align)) };
    }
    unsafe { heap.dealloc(small, layout(16, 16)) };
    assert_eq!(
        heap.free_block_count(),
        1,
        "front padding was kept free and merged back"
    );
    assert_eq!(heap.free_bytes(), 64 * 1024);
}

#[test]
fn realloc_shrinks_in_place() {
    let mut heap = FirstFit::new(4096);
    let l = layout(1000, 8);
    let p = heap.alloc(l).unwrap();
    let _guard = heap.alloc(layout(16, 16)).unwrap();
    fill(p, 1000, 7);
    let before = heap.free_bytes();
    let q = unsafe { heap.realloc(p, l, 100) }.unwrap();
    assert_eq!(q, p);
    assert!(check(q, 100, 7));
    assert_eq!(heap.free_bytes(), before + 1008 - 112);
}

#[test]
fn realloc_grows_in_place_when_the_next_block_is_free() {
    let mut heap = FirstFit::new(4096);
    let l = layout(100, 8);
    let p = heap.alloc(l).unwrap();
    fill(p, 100, 9);
    let q = unsafe { heap.realloc(p, l, 2000) }.unwrap();
    assert_eq!(q, p, "the tail was free: no move");
    assert!(check(q, 100, 9));
    assert_eq!(heap.free_bytes(), 4096 - 2000);
    // Exactly consuming the next free block.
    let r = unsafe { heap.realloc(q, layout(2000, 8), 4096) }.unwrap();
    assert_eq!(r, p);
    assert_eq!(heap.free_block_count(), 0);
}

#[test]
fn realloc_moves_when_it_must() {
    let mut heap = FirstFit::new(4096);
    let l = layout(64, 8);
    let p = heap.alloc(l).unwrap();
    let wall = heap.alloc(layout(16, 16)).unwrap();
    fill(p, 64, 3);
    let q = unsafe { heap.realloc(p, l, 512) }.unwrap();
    assert_ne!(q, p);
    assert!(check(q, 64, 3), "contents moved along");
    assert_eq!(addr(q) % 8, 0);
    // The old block is free again: a 64-byte request fits there.
    assert_eq!(heap.alloc(layout(64, 8)), Some(p));
    let _ = wall;
}

#[test]
fn realloc_failure_keeps_the_block() {
    let mut heap = FirstFit::new(1024);
    let l = layout(400, 8);
    let p = heap.alloc(l).unwrap();
    let _wall = heap.alloc(layout(400, 8)).unwrap();
    fill(p, 400, 5);
    let free = heap.free_bytes();
    assert!(unsafe { heap.realloc(p, l, 800) }.is_none());
    assert!(check(p, 400, 5));
    assert_eq!(heap.free_bytes(), free);
    unsafe { heap.dealloc(p, l) };
}

/// Random allocs, frees and reallocs against a model. Every live block keeps its bytes (so no
/// overlap), and freeing everything leaves one free block covering the whole region.
#[test]
fn randomized_against_a_model() {
    let cap = 256 * 1024;
    let mut heap = FirstFit::new(cap);
    let mut rng = Rng(0xdead_beef_cafe_f00d);
    let mut live: Vec<(NonNull<u8>, Layout, u8)> = Vec::new();
    let mut tag = 0u8;
    for step in 0..10_000 {
        let roll = rng.below(10);
        if live.is_empty() || roll < 5 {
            let size = rng.below(3000);
            let align = 1usize << rng.below(10);
            let l = layout(size, align);
            let Some(p) = heap.alloc(l) else { continue };
            assert_eq!(addr(p) % align, 0, "step {step}");
            assert!(heap.contains(p.as_ptr()));
            tag = tag.wrapping_add(1);
            fill(p, size, tag);
            live.push((p, l, tag));
        } else if roll < 8 {
            let (p, l, t) = live.swap_remove(rng.below(live.len()));
            assert!(check(p, l.size(), t), "step {step}: block overwritten");
            unsafe { heap.dealloc(p, l) };
        } else {
            let i = rng.below(live.len());
            let (p, l, t) = live[i];
            let new_size = rng.below(4000);
            if let Some(q) = unsafe { heap.realloc(p, l, new_size) } {
                assert_eq!(addr(q) % l.align(), 0);
                assert!(
                    check(q, l.size().min(new_size), t),
                    "step {step}: realloc lost data"
                );
                fill(q, new_size, t);
                live[i] = (q, layout(new_size, l.align()), t);
            } else {
                assert!(check(p, l.size(), t));
            }
        }
        let used: usize = live
            .iter()
            .map(|(_, l, _)| block_size(l.size()).unwrap())
            .sum();
        assert_eq!(
            heap.free_bytes() + used,
            cap,
            "step {step}: bytes lost or counted twice"
        );
    }
    let mut ranges: Vec<(usize, usize)> =
        live.iter().map(|(p, l, _)| (addr(*p), l.size())).collect();
    ranges.sort();
    for w in ranges.windows(2) {
        assert!(w[0].0 + w[0].1 <= w[1].0, "overlapping blocks");
    }
    for (p, l, t) in live.drain(..) {
        assert!(check(p, l.size(), t));
        unsafe { heap.dealloc(p, l) };
    }
    assert_eq!(heap.free_bytes(), cap);
    assert_eq!(heap.free_block_count(), 1, "everything coalesced back");
}
