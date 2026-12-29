// GOAL
//   Practise const generics on a type: `Matrix<R, C>` whose shape is part of its type, so a
//   product only type-checks when the inner dimensions agree.
//
// DO
//   1. `identity` returns the N × N identity matrix (1 on the diagonal, 0 elsewhere).
//   2. `mul` multiplies an R × K matrix by a K × C one. Entry (i, j) of the result is the sum over
//      k of self[i][k] * other[k][j].
//   3. `main` has a product whose shapes don't match. Fix it by transposing one side (don't change
//      the matrices themselves).
//
// RULES
//   - Leave the tests as they are. In `main`, change only what the steps say.
//
// PRINTS, when it's right
//   [[50, 68], [122, 167]]
//
// `rbe` also runs the tests at the bottom of this file.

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
        todo!()
    }
}

impl<const N: usize> Matrix<N, N> {
    fn identity() -> Self {
        todo!()
    }
}

fn main() {
    let a = Matrix::new([[1, 2, 3], [4, 5, 6]]); // 2 × 3
    let b = Matrix::new([[7, 8, 9], [10, 11, 12]]); // 2 × 3
    let p = a.mul(&b);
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
