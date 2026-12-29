fn reverse(pair: (i32, bool)) -> (bool, i32) {
    let (int_param, bool_param) = pair;
    (bool_param, int_param)
}

#[derive(Debug, PartialEq)]
struct Matrix(f32, f32, f32, f32);

fn transpose(m: Matrix) -> Matrix {
    let Matrix(a, b, c, d) = m;
    Matrix(a, c, b, d)
}

fn main() {
    // The trailing comma makes this a tuple.
    let one: (u32,) = (5,);
    println!("{one:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed() {
        assert_eq!(reverse((1, true)), (true, 1));
    }

    #[test]
    fn transposed() {
        assert_eq!(
            transpose(Matrix(1.1, 1.2, 2.1, 2.2)),
            Matrix(1.1, 2.1, 1.2, 2.2)
        );
    }
}
