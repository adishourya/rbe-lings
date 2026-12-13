fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn middle(xs: &[i32]) -> &[i32] {
    if xs.len() < 2 {
        &[]
    } else {
        &xs[1..xs.len() - 1]
    }
}

fn safe_get(xs: &[i32], i: usize) -> Option<i32> {
    xs.get(i).copied()
}

fn main() {
    let zeros = [0; 500];
    println!("{}", zeros.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let a: [i32; 5] = [1, 2, 3, 4, 5];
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
