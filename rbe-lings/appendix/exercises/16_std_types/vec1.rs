// Practises: building vectors (`collect`, `vec!`), `push`/`pop`, `get`, `iter_mut`, `enumerate`,
// and why you can't hold a reference into a `Vec` while you push to it.
// RBE: Std library types → Vectors
//
// Fill in the `todo!()`s, then fix the compile error in `first_then_push`.

// The squares of 1..=n, e.g. 3 -> [1, 4, 9]. Use an iterator and `collect`.
fn squares(n: u32) -> Vec<u32> {
    todo!()
}

// Push `x` only if the vector is empty or `x` is bigger than the current last element.
fn push_if_bigger(v: &mut Vec<i32>, x: i32) {
    todo!()
}

// Remove the last element and return it doubled; `None` if the vector is empty.
fn pop_doubled(v: &mut Vec<i32>) -> Option<i32> {
    todo!()
}

// Multiply every element by its index, in place: [5, 5, 5] -> [0, 5, 10].
fn scale_by_index(v: &mut [i32]) {
    todo!()
}

// Returns the first element as it was before pushing 99.
fn first_then_push(mut v: Vec<i32>) -> (i32, usize) {
    let first = &v[0];
    // TODO: this doesn't compile: `push` may reallocate the buffer `first` points into.
    // Copy the value out instead of keeping a reference.
    v.push(99);
    (*first, v.len())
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
