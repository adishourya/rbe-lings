# Changing what's shared: `RefCell`

The rule "many may look, or one may change" is checked by the compiler. Sometimes you know that
it's fine, but the compiler can't see it. A `RefCell` checks the same rule *while the program
runs*:

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let basket = Rc::new(RefCell::new(vec!["tea"]));
    let same = Rc::clone(&basket);

    same.borrow_mut().push("cake"); // change it
    println!("{:?}", basket.borrow()); // look: ["tea", "cake"]
}
```

`borrow()` gives something like a `&`, `borrow_mut()` something like a `&mut`. If there's a
`borrow_mut` while another borrow is active, the program panics: `already borrowed`. So the rule
isn't gone, only checked later. Keep such borrows short.

`Rc<RefCell<T>>` is the combination for "several owners who can all change it". For small `Copy`
values there's `Cell`, with `get` and `set`, which can't panic.

Take this as the last resort. If you reach for `Rc<RefCell<...>>` often, look again at who should
own what. Usually there's a simpler way, for instance a `Vec` of things and positions in it instead
of pointers.

## A circle never ends

If a parent holds an `Rc` of its child, and the child one of its parent, each keeps the other
alive. The counts never reach zero, and the memory is never given back. So one direction has to be
a `Weak`, a pointer that doesn't count:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Folder {
    name: String,
    parent: Option<Weak<Folder>>,
    children: RefCell<Vec<Rc<Folder>>>,
}

fn main() {
    let home = Rc::new(Folder { name: "home".into(), parent: None, children: RefCell::default() });
    let docs = Rc::new(Folder {
        name: "docs".into(),
        parent: Some(Rc::downgrade(&home)),
        children: RefCell::default(),
    });
    home.children.borrow_mut().push(Rc::clone(&docs));

    if let Some(parent) = docs.parent.as_ref().and_then(|p| p.upgrade()) {
        println!("{} is in {}", docs.name, parent.name); // docs is in home
    }
    println!("{}", home.children.borrow().len());
}
```

`upgrade` gives an `Option`: the parent may be gone by now.

> **Footgun** Rust doesn't promise that memory never leaks. A circle of `Rc` is the usual way to do
> it. It's a waste, but not dangerous: nobody reads what's been given back.
