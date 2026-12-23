fn main() {
    let bill = 4300;
    let friends = 3;

    let each = bill / friends;
    let left_over = bill % friends;

    println!("Each pays {each} cents");
    println!("Left over: {left_over} cents");
}
