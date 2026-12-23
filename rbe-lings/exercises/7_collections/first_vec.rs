// TODO: finish the functions.
// - `evens(n)`: a Vec with the even numbers from 2 up to n
// - `at(list, position)`: the item, or 0 if there's no such position. Use `get`.
// - `without_zeros(list)`: a new Vec with everything that isn't 0

fn evens(n: i32) -> Vec<i32> {
    let mut list = Vec::new();
    list
}

fn at(list: &[i32], position: usize) -> i32 {
    list[position]
}

fn main() {
    println!("{:?}", evens(9));
    println!("{} {}", at(&[5, 6], 1), at(&[5, 6], 9));
    println!("{:?}", without_zeros(&[350, 0, 1200, 0]));
}
