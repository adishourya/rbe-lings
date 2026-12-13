// Practises: tuples as values, destructuring with `let`, tuple structs.
// RBE: Primitives → Tuples

fn reverse(pair: (i32, bool)) -> (bool, i32) {
    // Destructure `pair` with `let (a, b) = pair;` and return it swapped.
    todo!()
}

#[derive(Debug, PartialEq)]
struct Matrix(f32, f32, f32, f32);

fn transpose(m: Matrix) -> Matrix {
    // Matrix(a, b, c, d) is the 2x2 matrix [[a, b], [c, d]].
    // Fields of a tuple struct are `m.0`, `m.1`, ... or destructure: `let Matrix(a, b, c, d) = m;`
    todo!()
}

fn main() {
    // TODO: a one-element tuple needs a trailing comma, otherwise it is just a parenthesised value.
    let one: (u32,) = (5);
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
