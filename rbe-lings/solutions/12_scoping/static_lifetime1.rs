use std::fmt::Debug;

static LIMIT: u32 = 100;

fn later<T: Debug + 'static>(t: T) -> impl Fn() -> String {
    move || format!("later: {t:?}")
}

fn remember() -> String {
    let n = 5;
    // `T: 'static` doesn't mean "lives forever"; it means "holds no borrow that could expire".
    // An owned `i32` qualifies, a `&i32` pointing at a local doesn't.
    let f = later(n);
    f()
}

fn capped(n: &u32) -> &u32 {
    if *n > LIMIT { &LIMIT } else { n }
}

fn intern(s: String) -> &'static str {
    // Leaking gives up the ability to free the memory, and that is what makes `'static` true.
    s.leak()
}

fn main() {
    println!("{}", remember());
    println!("{}", capped(&250));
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
