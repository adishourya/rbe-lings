// GOAL
//   `Rc::clone` looks like the expensive `clone`. Show that it copies no letters.
//
// DO
//   1. Repair `share(text)`: give back one more owner of the same text. Now it copies the letters.
//   2. Repair `same_letters(a, b)`: give back whether the letters of both are at the same address.
//      Compare `as_ptr()` of the texts. `==` isn't enough, because a copy has equal letters too.
//   3. Finish `owners(text)`: give back how many owners the text has now.
//
// RULES
//   - Leave `main`, the tests and the first lines of the functions as they are.
//
// PRINTS, when it's right
//   2 true
//   1 false
//
// `rbe` also runs the tests at the bottom of this file.

use std::rc::Rc;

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
