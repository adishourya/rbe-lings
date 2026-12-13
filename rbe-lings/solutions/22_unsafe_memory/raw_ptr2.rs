use std::ptr;

fn rotate_right_one<T>(s: &mut [T]) {
    let n = s.len();
    if n < 2 {
        return;
    }
    let p = s.as_mut_ptr();
    // SAFETY: all offsets are < n, inside `s`. `read` makes a bitwise copy of the last element,
    // so for a moment it exists twice; `copy` (memmove: the ranges overlap) then overwrites
    // that slot with element n-2, and `write` puts the saved value at the front WITHOUT dropping
    // what was there (element 0, which `copy` already moved to slot 1). Every value ends up
    // owned exactly once. Nothing in between can panic, so no half-done state is observable.
    unsafe {
        let last = p.add(n - 1).read();
        ptr::copy(p, p.add(1), n - 1);
        p.write(last);
    }
}

fn concat<T: Copy>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::with_capacity(a.len() + b.len());
    // SAFETY: `out` has capacity for `a.len() + b.len()` elements, so both destination ranges
    // are inside its allocation; a fresh allocation can't overlap the borrowed inputs. After
    // the copies, the first `a.len() + b.len()` slots are initialised, which is exactly what
    // `set_len` requires. `T: Copy`, so duplicating the bits doesn't duplicate ownership.
    unsafe {
        let dst = out.as_mut_ptr();
        ptr::copy_nonoverlapping(a.as_ptr(), dst, a.len());
        ptr::copy_nonoverlapping(b.as_ptr(), dst.add(a.len()), b.len());
        out.set_len(a.len() + b.len());
    }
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
