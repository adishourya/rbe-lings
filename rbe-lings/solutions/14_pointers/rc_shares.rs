use std::rc::Rc;

fn share(text: &Rc<String>) -> Rc<String> {
    Rc::clone(text)
}

fn same_letters(a: &Rc<String>, b: &Rc<String>) -> bool {
    a.as_ptr() == b.as_ptr()
}

fn owners(text: &Rc<String>) -> usize {
    Rc::strong_count(text)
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
