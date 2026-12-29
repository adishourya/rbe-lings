// GOAL
//   Practise bitwise moves with `ptr::read`, `ptr::copy` (overlapping) and `ptr::write`, and
//   filling a `Vec`'s spare capacity with `ptr::copy_nonoverlapping` + `set_len`.
//
// DO
//   1. `rotate_right_one`: move the last element to the front and shift the rest one slot right,
//      WITHOUT `Clone`: `read` the last element out, `copy` the others over, `write` it back. The
//      tests use `String`s and count drops, so a duplicated or lost value will show.
//   2. `concat`: allocate once with `Vec::with_capacity`, copy both slices into the spare capacity
//      with `copy_nonoverlapping`, then `set_len`.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   ["c", "a", "b"] [1, 2, 3]
//
// `rbe` also runs the tests at the bottom of this file.

use std::ptr;

fn rotate_right_one<T>(s: &mut [T]) {
    let n = s.len();
    if n < 2 {
        return;
    }
    let p = s.as_mut_ptr();
    todo!()
}

fn concat<T: Copy>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::with_capacity(a.len() + b.len());
    todo!();
    out
}

fn main() {
    let mut v = vec!["a".to_string(), "b".into(), "c".into()];
    rotate_right_one(&mut v);
    println!("{v:?} {:?}", concat(&[1, 2], &[3]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static DROPS: Cell<usize> = const { Cell::new(0) };
    }

    #[derive(Debug, PartialEq)]
    struct Noisy(String);

    impl Drop for Noisy {
        fn drop(&mut self) {
            DROPS.with(|d| d.set(d.get() + 1));
        }
    }

    #[test]
    fn rotates_strings() {
        let mut v: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
        rotate_right_one(&mut v);
        assert_eq!(v, ["d", "a", "b", "c"]);
        let mut one = vec![1];
        rotate_right_one(&mut one);
        assert_eq!(one, [1]);
    }

    #[test]
    fn rotation_moves_not_copies() {
        DROPS.with(|d| d.set(0));
        {
            let mut v: Vec<Noisy> = (0..5).map(|i| Noisy(i.to_string())).collect();
            rotate_right_one(&mut v);
            rotate_right_one(&mut v);
            let names: Vec<&str> = v.iter().map(|n| n.0.as_str()).collect();
            assert_eq!(names, ["3", "4", "0", "1", "2"]);
            assert_eq!(
                DROPS.with(|d| d.get()),
                0,
                "a value was dropped during the rotation"
            );
        }
        assert_eq!(
            DROPS.with(|d| d.get()),
            5,
            "every element must be dropped exactly once"
        );
    }

    #[test]
    fn concats() {
        assert_eq!(concat(&[1, 2, 3], &[4, 5]), [1, 2, 3, 4, 5]);
        assert_eq!(concat::<u8>(&[], &[]), []);
        assert_eq!(concat(&["x"], &[]), ["x"]);
        let v = concat(&[1u64; 100], &[2; 50]);
        assert_eq!(v.len(), 150);
        assert_eq!(v.iter().sum::<u64>(), 200);
    }
}
