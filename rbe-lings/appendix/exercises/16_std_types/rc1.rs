// Practises: `Rc` (reference counting) for shared ownership: `Rc::clone` copies the pointer and
// bumps the count, dropping a clone lowers it, and the value is freed when it reaches 0.
// RBE: Std library types → Rc
//
// TODO (1): in `trace`, predict each count before running the test: replace the 0s in the test.
// TODO (2): fill in `make_gadgets` so that every gadget shares ONE `Owner`.

use std::rc::Rc;

fn trace() -> [usize; 4] {
    let a = Rc::new(String::from("shared"));
    let c1 = Rc::strong_count(&a);
    let b = Rc::clone(&a);
    let c2;
    {
        let _c = Rc::clone(&b);
        c2 = Rc::strong_count(&a);
    }
    let c3 = Rc::strong_count(&b);
    drop(a);
    let c4 = Rc::strong_count(&b);
    [c1, c2, c3, c4]
}

#[derive(Debug)]
struct Owner {
    name: String,
}

#[derive(Debug)]
struct Gadget {
    id: u32,
    owner: Rc<Owner>,
}

// Gadgets with ids 1..=n, all pointing at the same `Owner`.
fn make_gadgets(owner_name: &str, n: u32) -> Vec<Gadget> {
    todo!()
}

fn main() {
    for g in make_gadgets("Gadget Man", 2) {
        println!("Gadget {} owned by {}", g.id, g.owner.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(trace(), [0, 0, 0, 0]);
    }

    #[test]
    fn shared_owner() {
        let gadgets = make_gadgets("Gadget Man", 3);
        assert_eq!(gadgets.len(), 3);
        assert_eq!(gadgets[2].id, 3);
        assert_eq!(gadgets[0].owner.name, "Gadget Man");
        // One allocation, three owners.
        assert!(Rc::ptr_eq(&gadgets[0].owner, &gadgets[2].owner));
        assert_eq!(Rc::strong_count(&gadgets[0].owner), 3);
    }
}
