fn last(list: &[i32]) -> Option<i32> {
    if list.is_empty() {
        return None;
    }
    let p = list.as_ptr();
    // SAFETY: the list isn't empty, so len - 1 is inside it.
    unsafe { Some(*p.add(list.len() - 1)) }
}

fn swap(list: &mut [i32], i: usize, j: usize) -> bool {
    if i >= list.len() || j >= list.len() {
        return false;
    }
    let p = list.as_mut_ptr();
    // SAFETY: both positions are inside the list, which we've borrowed with &mut. `ptr::swap`
    // allows i == j.
    unsafe {
        std::ptr::swap(p.add(i), p.add(j));
    }
    true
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
