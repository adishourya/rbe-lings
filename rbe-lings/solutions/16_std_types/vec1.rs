fn squares(n: u32) -> Vec<u32> {
    (1..=n).map(|i| i * i).collect()
}

fn push_if_bigger(v: &mut Vec<i32>, x: i32) {
    // `last` returns an `Option<&i32>`, so the empty case falls out naturally.
    match v.last() {
        Some(&last) if x <= last => {}
        _ => v.push(x),
    }
}

fn pop_doubled(v: &mut Vec<i32>) -> Option<i32> {
    v.pop().map(|x| x * 2)
}

fn scale_by_index(v: &mut [i32]) {
    for (i, x) in v.iter_mut().enumerate() {
        *x *= i as i32;
    }
}

fn first_then_push(mut v: Vec<i32>) -> (i32, usize) {
    // `i32` is `Copy`: copying it ends the borrow of `v` before `push` needs `&mut v`.
    let first = v[0];
    v.push(99);
    (first, v.len())
}

fn main() {
    println!("{:?}", squares(4));
    let mut v = vec![1, 4, 9];
    push_if_bigger(&mut v, 3);
    push_if_bigger(&mut v, 20);
    println!("{:?}", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build() {
        assert_eq!(squares(4), vec![1, 4, 9, 16]);
        assert!(squares(0).is_empty());
    }

    #[test]
    fn push_and_pop() {
        let mut v = Vec::new();
        for x in [3, 1, 4, 1, 5, 9, 2, 6] {
            push_if_bigger(&mut v, x);
        }
        assert_eq!(v, [3, 4, 5, 9]);
        assert_eq!(pop_doubled(&mut v), Some(18));
        assert_eq!(v.len(), 3);
        assert_eq!(pop_doubled(&mut Vec::new()), None);
    }

    #[test]
    fn in_place() {
        let mut v = vec![5, 5, 5, 5];
        scale_by_index(&mut v);
        assert_eq!(v, [0, 5, 10, 15]);
    }

    #[test]
    fn copy_before_push() {
        assert_eq!(first_then_push(vec![7, 8]), (7, 3));
    }
}
