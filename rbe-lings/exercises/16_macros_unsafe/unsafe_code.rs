// GOAL
//   Write two functions with `unsafe` inside that are safe for everybody who calls them, whatever
//   they pass in.
//
// DO
//   1. Repair `last(list)`: it gives back the last number in Some, read through a raw pointer, or
//      None for an empty list. Now an empty list goes wrong.
//   2. Write `swap(list, i, j)`: it takes a `&mut [i32]` and two positions (usize). It swaps these
//      two items through raw pointers, and gives back true. If one of the positions doesn't exist,
//      it changes nothing and gives back false. (`list.as_mut_ptr()` and `std::ptr::swap(a, b)`)
//
// RULES
//   - Keep raw pointers and `unsafe` in both functions.
//   - Above each `unsafe` block, write a comment that begins with SAFETY: (in capitals, with the
//     colon) and says why nothing can go wrong there.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   true false
//   [3, 2, 1] Some(1) None
//
// `rbe` also runs the tests at the bottom of this file.

fn last(list: &[i32]) -> Option<i32> {
    let p = list.as_ptr();
    unsafe { Some(*p.add(list.len() - 1)) } // what about an empty list?
}

fn main() {
    let mut list = [1, 2, 3];
    println!("{} {}", swap(&mut list, 0, 2), swap(&mut list, 0, 3));
    println!("{list:?} {:?} {:?}", last(&list), last(&[]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(last(&[]), None);
        assert_eq!(last(&[4, 5]), Some(5));
        let mut list = [1, 2, 3];
        assert!(swap(&mut list, 0, 2) && swap(&mut list, 1, 1));
        assert_eq!(list, [3, 2, 1]);
        assert!(!swap(&mut list, 0, 3) && !swap(&mut list, 7, 0));
        assert_eq!(list, [3, 2, 1]);
    }
}
