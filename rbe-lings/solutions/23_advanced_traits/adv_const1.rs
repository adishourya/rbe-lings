#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix<const R: usize, const C: usize> {
    data: [[i64; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn new(data: [[i64; C]; R]) -> Self {
        Matrix { data }
    }

    fn transpose(&self) -> Matrix<C, R> {
        let mut data = [[0; R]; C];
        for (i, row) in self.data.iter().enumerate() {
            for (j, &x) in row.iter().enumerate() {
                data[j][i] = x;
            }
        }
        Matrix { data }
    }

    // `C2` is the column count of the right-hand side. The `K` of the lesson is this
    // impl's `C`: the left matrix's columns must equal the right matrix's rows.
    fn mul<const C2: usize>(&self, other: &Matrix<C, C2>) -> Matrix<R, C2> {
        let mut data = [[0; C2]; R];
        for (i, out_row) in data.iter_mut().enumerate() {
            for (j, cell) in out_row.iter_mut().enumerate() {
                // `C` is a compile-time constant, so this inner loop has a fixed trip count.
                *cell = (0..C).map(|k| self.data[i][k] * other.data[k][j]).sum();
            }
        }
        Matrix { data }
    }
}

impl<const N: usize> Matrix<N, N> {
    fn identity() -> Self {
        // `from_fn` builds an array of any length `N` from its index; nested, it builds rows.
        Matrix {
            data: std::array::from_fn(|i| std::array::from_fn(|j| i64::from(i == j))),
        }
    }
}

fn main() {
    let a = Matrix::new([[1, 2, 3], [4, 5, 6]]); // 2 × 3
    let b = Matrix::new([[7, 8, 9], [10, 11, 12]]); // 2 × 3
    // 2 × 3 times 3 × 2: the inner dimensions now agree, so the result is 2 × 2.
    let p = a.mul(&b.transpose());
    println!("{:?}", p.data);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_neutral() {
        let i3 = Matrix::<3, 3>::identity();
        assert_eq!(i3.data, [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
        let a = Matrix::new([[1, 2, 3], [4, 5, 6]]);
        assert_eq!(a.mul(&i3), a);
        assert_eq!(Matrix::<2, 2>::identity().mul(&a), a);
    }

    #[test]
    fn product_shapes() {
        let a = Matrix::new([[1, 2, 3], [4, 5, 6]]); // 2 × 3
        let b = Matrix::new([[1, 0], [0, 1], [2, 2]]); // 3 × 2
        let ab: Matrix<2, 2> = a.mul(&b);
        assert_eq!(ab.data, [[7, 8], [16, 17]]);
        let ba: Matrix<3, 3> = b.mul(&a);
        assert_eq!(ba.data, [[1, 2, 3], [4, 5, 6], [10, 14, 18]]);
    }

    #[test]
    fn row_times_column() {
        let row = Matrix::new([[1, 2, 3]]);
        let dot: Matrix<1, 1> = row.mul(&row.transpose());
        assert_eq!(dot.data, [[14]]);
    }
}
