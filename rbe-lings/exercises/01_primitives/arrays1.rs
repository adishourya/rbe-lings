// Practises: fixed-size arrays `[T; N]`, slices `&[T]`, slicing with ranges, `.get()`.
// RBE: Primitives → Arrays and Slices

// TODO: implement the three functions below.
fn sum(xs: &[i32]) -> i32 {
    // A slice knows its length. Loop over it, or use `.iter().sum()`.
    todo!()
}

fn middle(xs: &[i32]) -> &[i32] {
    // Return everything except the first and last element.
    // Return an empty slice if there are fewer than 2 elements.
    todo!()
}

fn safe_get(xs: &[i32], i: usize) -> Option<i32> {
    // Indexing with `xs[i]` panics when out of bounds; `.get(i)` returns an Option<&i32>.
    todo!()
}

fn main() {
    // An array of 500 zeros, with the type written out.
    let zeros = [0; 500];
    println!("{}", zeros.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let a: [i32; 5] = [1, 2, 3, 4, 5];
        // Arrays coerce to slices automatically when borrowed.
        assert_eq!(sum(&a), 15);
        assert_eq!(sum(&a[1..3]), 5);
        assert_eq!(sum(&[]), 0);
    }

    #[test]
    fn middles() {
        assert_eq!(middle(&[1, 2, 3, 4]), &[2, 3]);
        assert_eq!(middle(&[1]), &[] as &[i32]);
        assert_eq!(middle(&[]), &[] as &[i32]);
    }

    #[test]
    fn gets() {
        assert_eq!(safe_get(&[10, 20], 1), Some(20));
        assert_eq!(safe_get(&[10, 20], 2), None);
    }
}
