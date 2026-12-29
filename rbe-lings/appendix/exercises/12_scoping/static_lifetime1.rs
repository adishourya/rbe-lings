// Practises: the two meanings of `'static`: a `&'static T` reference (data that lives until the
// program ends: statics, string literals, leaked boxes) and a `T: 'static` bound (`T` holds no
// short-lived references, which every owned value satisfies).
// RBE: Scoping rules → Lifetimes → Static

use std::fmt::Debug;

static LIMIT: u32 = 100;

// The returned closure may be kept around forever, so whatever it captures must be `'static`.
fn later<T: Debug + 'static>(t: T) -> impl Fn() -> String {
    move || format!("later: {t:?}")
}

fn remember() -> String {
    let n = 5;
    // TODO (1): "`n` does not live long enough ... argument requires that `n` is borrowed for
    // `'static`". A reference to a local can never be `'static`, but the owned value is.
    // Fix it by changing one character.
    let f = later(&n);
    f()
}

// TODO (2): return `&LIMIT` if `n` is above the limit, and `n` otherwise. `&LIMIT` is a
// `&'static u32`, which coerces to the shorter lifetime of the result.
fn capped(n: &u32) -> &u32 {
    todo!()
}

// TODO (3): turn the `String` into a `&'static str` by leaking it: its memory is never freed, so a
// reference to it is valid for the rest of the program. (`String` has a method for exactly this.)
fn intern(s: String) -> &'static str {
    todo!()
}

fn main() {
    println!("{}", remember());
    println!("{}", capped(&250));
    // String literals are `&'static str`: they are stored in the program's binary.
    let literal: &'static str = "in read-only memory";
    println!("{literal} / {}", intern(format!("built at {}", "runtime")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_is_static() {
        assert_eq!(remember(), "later: 5");
        assert_eq!(later(String::from("hi"))(), "later: \"hi\"");
    }

    #[test]
    fn caps() {
        let small = 7;
        assert_eq!(*capped(&small), 7);
        assert_eq!(*capped(&1000), 100);
        assert!(std::ptr::eq(capped(&1000), &LIMIT));
    }

    #[test]
    fn interned() {
        let s: &'static str = intern(format!("id-{}", 42));
        assert_eq!(s, "id-42");
    }
}
