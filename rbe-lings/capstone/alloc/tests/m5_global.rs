//! Milestone 5: SpinLock and RbeAlloc as the global allocator.
//! Run: `cargo test -p rbe-alloc --test m5_global -- --nocapture` (to see the timings).
//!
//! This whole test binary (the test harness included) allocates through `RbeAlloc`.

use rbe_alloc::{RbeAlloc, SpinLock};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

#[global_allocator]
static GLOBAL: RbeAlloc = RbeAlloc::new(4 << 20, 16 << 20);

// ---- SpinLock ----

#[test]
fn spinlock_basics() {
    let lock = SpinLock::new(5);
    {
        let mut g = lock.lock();
        *g += 1;
        assert!(lock.try_lock().is_none(), "held: try_lock must fail");
    }
    assert_eq!(*lock.try_lock().expect("released on drop"), 6);
    let mut lock = lock;
    *lock.get_mut() += 1;
    assert_eq!(lock.into_inner(), 7);
}

#[test]
fn spinlock_counts_exactly_across_threads() {
    let lock = Arc::new(SpinLock::new((0u64, 0u64)));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let lock = Arc::clone(&lock);
            thread::spawn(move || {
                for _ in 0..5_000 {
                    let mut g = lock.lock();
                    // Two separate writes: another thread must never see them half done.
                    g.0 += 1;
                    assert_eq!(g.0, g.1 + 1);
                    g.1 += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(*lock.lock(), (40_000, 40_000));
}

// ---- RbeAlloc as the global allocator ----

#[test]
fn routes_each_size_to_its_tier() {
    let before = GLOBAL.stats();
    let small = Box::new(1u64);
    let after_small = GLOBAL.stats();
    assert!(
        after_small.small > before.small,
        "a Box<u64> comes from SizeClasses"
    );
    let large = vec![1u8; 100_000];
    let after_large = GLOBAL.stats();
    assert!(
        after_large.large > after_small.large,
        "100 kB comes from FirstFit"
    );
    let huge = vec![2u8; 32 << 20];
    assert!(
        GLOBAL.stats().system > after_large.system,
        "32 MiB doesn't fit: System"
    );
    assert_eq!((*small, large[99_999], huge[(32 << 20) - 1]), (1, 1, 2));
}

#[test]
fn vec_growth_keeps_contents() {
    let mut v = Vec::new();
    for i in 0..200_000u32 {
        v.push(i);
    }
    assert!(v.iter().enumerate().all(|(i, &x)| x == i as u32));
    v.truncate(10);
    v.shrink_to_fit();
    assert_eq!(v, (0..10).collect::<Vec<_>>());
}

#[test]
fn strings_and_maps() {
    let mut s = String::new();
    for i in 0..2_000 {
        s.push_str(&i.to_string());
        s.push(',');
    }
    assert!(s.starts_with("0,1,2,3,"));
    assert!(s.ends_with("1998,1999,"));

    let mut map: HashMap<String, Vec<usize>> = HashMap::new();
    for i in 0..20_000usize {
        map.entry(format!("key{}", i % 997)).or_default().push(i);
    }
    assert_eq!(map.len(), 997);
    assert_eq!(map["key5"].len(), 21);
    map.retain(|k, _| k.len() == 4);
    assert_eq!(map.len(), 10);
}

#[test]
fn boxes_and_trait_objects() {
    let items: Vec<Box<dyn Fn(i32) -> i32>> = (0..1000)
        .map(|i| Box::new(move |x| x + i) as Box<dyn Fn(i32) -> i32>)
        .collect();
    assert_eq!(
        items.iter().map(|f| f(1)).sum::<i32>(),
        1000 + 999 * 1000 / 2
    );
    let nested: Box<Box<Box<[u16; 600]>>> = Box::new(Box::new(Box::new([3; 600])));
    assert_eq!(nested.iter().map(|&x| x as u32).sum::<u32>(), 1800);
}

#[test]
fn over_aligned_layouts() {
    for align in [8, 64, 512, 4096, 8192] {
        for size in [1, 100, 5000] {
            let l = Layout::from_size_align(size, align).unwrap();
            let p = unsafe { std::alloc::alloc(l) };
            assert!(!p.is_null());
            assert_eq!(p.addr() % align, 0, "size {size} align {align}");
            unsafe {
                p.write_bytes(0x5A, size);
                std::alloc::dealloc(p, l);
            }
        }
    }
}

#[test]
fn zeroed_and_realloc() {
    let l = Layout::from_size_align(3000, 8).unwrap();
    unsafe {
        let p = std::alloc::alloc_zeroed(l);
        assert!(std::slice::from_raw_parts(p, 3000).iter().all(|&b| b == 0));
        for i in 0..3000 {
            *p.add(i) = i as u8;
        }
        // Small -> large -> small, and back up again.
        let p = std::alloc::realloc(p, l, 40);
        assert!((0..40).all(|i| *p.add(i) == i as u8));
        let l40 = Layout::from_size_align(40, 8).unwrap();
        let p = std::alloc::realloc(p, l40, 50_000);
        assert!((0..40).all(|i| *p.add(i) == i as u8));
        std::alloc::dealloc(p, Layout::from_size_align(50_000, 8).unwrap());
    }
}

#[test]
fn many_threads() {
    let handles: Vec<_> = (0..8u64)
        .map(|t| {
            thread::spawn(move || {
                let mut seed = 0x1234_5678 ^ ((t + 1) * 0x9e37_79b9);
                let mut live: Vec<Vec<u64>> = Vec::new();
                for _ in 0..3_000 {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    if live.len() < 50 && seed % 3 != 0 {
                        let len = (seed >> 40) as usize % 600;
                        live.push(vec![seed; len]);
                    } else if let Some(v) = live.pop() {
                        assert!(v.iter().all(|&x| Some(&x) == v.first()));
                    }
                }
                live.into_iter().map(|v| v.len()).sum::<usize>()
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}

#[test]
fn freed_on_another_thread() {
    let (tx, rx) = mpsc::channel::<Box<[u8]>>();
    let producer = thread::spawn(move || {
        for i in 0..2_000usize {
            tx.send(vec![i as u8; i % 3000 + 1].into_boxed_slice())
                .unwrap();
        }
    });
    let mut n = 0;
    for b in rx {
        assert!(b.iter().all(|&x| x == b[0]));
        n += 1;
    }
    producer.join().unwrap();
    assert_eq!(n, 2_000);
}

/// Not a correctness test: compares a local RbeAlloc with the system allocator, and prints both.
#[test]
fn benchmark_against_system() {
    fn run(a: &dyn GlobalAlloc) -> std::time::Duration {
        let mut seed = 42u64;
        let mut live: Vec<(*mut u8, Layout)> = Vec::with_capacity(256);
        let start = Instant::now();
        for _ in 0..100_000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            if live.len() < 256 && seed.is_multiple_of(2) {
                let size = [8, 24, 64, 200, 1000, 5000][(seed >> 32) as usize % 6];
                let l = Layout::from_size_align(size, 8).unwrap();
                let p = unsafe { a.alloc(l) };
                assert!(!p.is_null());
                unsafe { p.write(1) };
                live.push((p, l));
            } else if let Some((p, l)) = live.pop() {
                unsafe { a.dealloc(p, l) };
            }
        }
        for (p, l) in live {
            unsafe { a.dealloc(p, l) };
        }
        start.elapsed()
    }
    let ours = RbeAlloc::new(1 << 20, 4 << 20);
    let t_ours = run(&ours);
    let t_system = run(&System);
    let s = ours.stats();
    println!(
        "RbeAlloc: {t_ours:?}  System: {t_system:?}  (served small/large/system: {}/{}/{})",
        s.small, s.large, s.system
    );
    assert_eq!(
        s.system, 0,
        "the local heap is big enough for this workload"
    );
    assert!(s.small > 0 && s.large > 0);
}
