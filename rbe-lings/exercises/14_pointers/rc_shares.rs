use std::rc::Rc;

// `Rc::clone` looks like the expensive `clone`. Prove that it isn't.
//
// TODO:
// - `share(text)`: one more owner of the same text, without copying a letter.
// - `same_letters(a, b)`: are the letters of both in the same place? (`as_ptr()`, not `==`: a copy has
//   equal letters, too)
// - `owners(text)`: how many owners there are now

fn share(text: &Rc<String>) -> Rc<String> {
    Rc::new(text.to_string())
}

fn same_letters(a: &Rc<String>, b: &Rc<String>) -> bool {
    a == b
}

fn owners(text: &Rc<String>) -> usize {
    todo!()
}

fn main() {
    let ann = Rc::new(String::from("Ann Smith, 12 Mill Road"));
    let shared = share(&ann);
    println!("{} {}", owners(&ann), same_letters(&ann, &shared));
    let copy = Rc::new(String::from(ann.as_str()));
    println!("{} {}", owners(&copy), same_letters(&ann, &copy));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let tea = Rc::new(String::from("tea"));
        let second = share(&tea);
        assert!(Rc::ptr_eq(&tea, &second), "share must not copy the text");
        assert!(same_letters(&tea, &second));
        assert!(!same_letters(&tea, &Rc::new(String::from("tea"))));
        assert_eq!(owners(&tea), 2);
        let moved = second; // a move makes no new owner
        assert_eq!(owners(&tea), 2);
        drop(moved);
        assert_eq!(owners(&tea), 1);
    }
}
