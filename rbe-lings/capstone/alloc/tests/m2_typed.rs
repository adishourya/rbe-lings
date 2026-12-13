//! Milestone 2: TypedArena. Run: `cargo test -p rbe-alloc --test m2_typed`

use rbe_alloc::TypedArena;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[test]
fn alloc_returns_the_value() {
    let arena = TypedArena::new();
    let x = arena.alloc(41);
    *x += 1;
    assert_eq!(*x, 42);
    assert_eq!(arena.len(), 1);
    assert!(!arena.is_empty());
}

#[test]
fn starts_empty_with_one_chunk() {
    let arena: TypedArena<String> = TypedArena::new();
    assert_eq!(arena.len(), 0);
    assert!(arena.is_empty());
    assert_eq!(arena.chunk_count(), 1);
}

#[test]
fn references_coexist() {
    let arena = TypedArena::new();
    let a = arena.alloc(String::from("a"));
    let b = arena.alloc(String::from("b"));
    a.push('!');
    b.push('?');
    assert_eq!((a.as_str(), b.as_str()), ("a!", "b?"));
}

#[test]
fn chunks_double() {
    let arena = TypedArena::new();
    let expect = |n: usize| match n {
        0..=8 => 1,
        9..=24 => 2,
        25..=56 => 3,
        _ => 4,
    };
    for i in 0..100usize {
        arena.alloc(i);
        assert_eq!(arena.chunk_count(), expect(i + 1), "after {} values", i + 1);
    }
    assert_eq!(arena.len(), 100);
}

#[test]
fn with_capacity_sets_the_first_chunk() {
    let arena = TypedArena::with_capacity(3);
    for i in 0..3 {
        arena.alloc(i);
    }
    assert_eq!(arena.chunk_count(), 1);
    arena.alloc(3);
    assert_eq!(arena.chunk_count(), 2);
    for i in 4..9 {
        arena.alloc(i);
    }
    assert_eq!(arena.chunk_count(), 2, "second chunk holds 6");
    arena.alloc(9);
    assert_eq!(arena.chunk_count(), 3);

    let tiny = TypedArena::with_capacity(0);
    tiny.alloc('x');
    tiny.alloc('y');
    assert_eq!(tiny.len(), 2);
}

#[test]
fn values_never_move() {
    let arena = TypedArena::with_capacity(1);
    let mut refs: Vec<&mut u64> = Vec::new();
    let mut addrs = Vec::new();
    for i in 0..2000u64 {
        let r = arena.alloc(i * 3);
        addrs.push((r as *mut u64).addr());
        refs.push(r);
    }
    for (i, r) in refs.iter_mut().enumerate() {
        assert_eq!(**r, i as u64 * 3, "value {i} changed");
        assert_eq!((&mut **r as *mut u64).addr(), addrs[i], "value {i} moved");
        **r += 1;
    }
    assert_eq!(*refs[1999], 1999 * 3 + 1);
}

#[test]
fn zero_sized_types() {
    let arena = TypedArena::new();
    for _ in 0..1000 {
        let unit: &mut () = arena.alloc(());
        *unit = ();
    }
    assert_eq!(arena.len(), 1000);
}

struct Noisy {
    id: usize,
    log: Rc<RefCell<Vec<usize>>>,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.id);
    }
}

#[test]
fn drops_every_value_in_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let arena = TypedArena::new();
        for id in 0..50 {
            arena.alloc(Noisy {
                id,
                log: Rc::clone(&log),
            });
        }
        assert!(
            log.borrow().is_empty(),
            "nothing is dropped while the arena lives"
        );
    }
    assert_eq!(*log.borrow(), (0..50).collect::<Vec<_>>());
}

#[test]
fn drops_counted_with_rc() {
    let token = Rc::new(());
    {
        let arena = TypedArena::with_capacity(2);
        for _ in 0..37 {
            arena.alloc(Rc::clone(&token));
        }
        assert_eq!(Rc::strong_count(&token), 38);
    }
    assert_eq!(
        Rc::strong_count(&token),
        1,
        "every value is dropped exactly once"
    );
}

#[test]
fn into_vec_keeps_order_and_drops_nothing() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let arena = TypedArena::with_capacity(2);
    for id in 0..20 {
        arena.alloc(Noisy {
            id,
            log: Rc::clone(&log),
        });
    }
    let v = arena.into_vec();
    assert!(log.borrow().is_empty());
    assert_eq!(
        v.iter().map(|n| n.id).collect::<Vec<_>>(),
        (0..20).collect::<Vec<_>>()
    );
    drop(v);
    assert_eq!(log.borrow().len(), 20);
}

// Values may point at each other, even in cycles: the arena outlives them all.
struct Node<'a> {
    name: &'static str,
    next: Cell<Option<&'a Node<'a>>>,
}

#[test]
fn values_can_borrow_each_other() {
    let arena = TypedArena::new();
    let a: &Node = arena.alloc(Node {
        name: "a",
        next: Cell::new(None),
    });
    let b: &Node = arena.alloc(Node {
        name: "b",
        next: Cell::new(Some(a)),
    });
    a.next.set(Some(b));
    let mut walk = Vec::new();
    let mut cur = a;
    for _ in 0..4 {
        walk.push(cur.name);
        cur = cur.next.get().unwrap();
    }
    assert_eq!(walk, ["a", "b", "a", "b"]);
}

#[test]
fn default_is_new() {
    let arena: TypedArena<i32> = TypedArena::default();
    arena.alloc(1);
    assert_eq!(arena.len(), 1);
}
