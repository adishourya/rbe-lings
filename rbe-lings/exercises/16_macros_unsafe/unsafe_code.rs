// TODO: both functions must be safe for everybody who calls them, whatever they pass in. Write a
// `// SAFETY:` comment at each `unsafe` block.
//
// - `last(list)`: the last number, read through a raw pointer. None for an empty list.
// - `swap(list, i, j)`: swaps two items through raw pointers. False, and no change, if a position
//   doesn't exist. (`list.as_mut_ptr()` and `std::ptr::swap(a, b)`)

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
