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

fn make_gadgets(owner_name: &str, n: u32) -> Vec<Gadget> {
    let owner = Rc::new(Owner {
        name: owner_name.to_string(),
    });
    // `Rc::clone` copies a pointer and bumps the count; the `Owner` itself is never copied.
    // The local `owner` is dropped at the end, leaving exactly one count per gadget.
    (1..=n)
        .map(|id| Gadget {
            id,
            owner: Rc::clone(&owner),
        })
        .collect()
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
        // a; a + b + _c; _c dropped at the end of the block; a dropped.
        assert_eq!(trace(), [1, 3, 2, 1]);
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
