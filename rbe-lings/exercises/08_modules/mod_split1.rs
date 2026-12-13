// Practises: how a module tree maps to files: `mod name;` in a file means "load `name.rs` (or
// `name/mod.rs`) and put its contents in a module called `name`". Inline, the same tree is a
// nest of `mod name { ... }` blocks.
// RBE: Modules → File hierarchy
//
// In a real project this exercise would be four files:
//
//     .
//     ├── my
//     │   ├── inaccessible.rs   // mod inaccessible   (private, inside my)
//     │   └── nested.rs         // pub mod nested     (inside my)
//     ├── my.rs                 // mod my             (declares `mod inaccessible; pub mod nested;`)
//     └── split.rs              // the crate root: `mod my;` + main
//
// One file can't hold four files, so the contents of each "file" are pasted below. But they
// were pasted flat, straight into the crate root, and the names clash.
//
// TODO: rebuild the tree with inline modules: wrap my.rs's contents in `mod my { ... }`, and
// inside it, the two files under `my/` in `mod inaccessible { ... }` and `pub mod nested { ... }`.
// Only the module lines need writing; the items themselves are already right.

// ===== split.rs =====

fn function() -> &'static str {
    "called `function()`"
}

fn main() {
    println!("{}", my::function());
    println!("{}", function());
    println!("{}", my::indirect_access());
    println!("{}", my::nested::function());
}

// ===== my.rs =====

pub fn function() -> &'static str {
    "called `my::function()`"
}

fn private_function() -> &'static str {
    "called `my::private_function()`"
}

pub fn indirect_access() -> String {
    format!(
        "called `my::indirect_access()`, that\n> {}\n> {}",
        private_function(),
        inaccessible::public_function()
    )
}

// ===== my/nested.rs =====

pub fn function() -> &'static str {
    "called `my::nested::function()`"
}

// ===== my/inaccessible.rs =====

pub fn public_function() -> &'static str {
    "called `my::inaccessible::public_function()`"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree() {
        assert_eq!(function(), "called `function()`");
        assert_eq!(my::function(), "called `my::function()`");
        assert_eq!(my::nested::function(), "called `my::nested::function()`");
        assert_eq!(
            my::indirect_access(),
            "called `my::indirect_access()`, that\n\
             > called `my::private_function()`\n\
             > called `my::inaccessible::public_function()`"
        );
    }
}
