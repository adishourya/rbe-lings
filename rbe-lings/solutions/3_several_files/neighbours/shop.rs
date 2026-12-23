use crate::money::print_line;

pub fn print_menu() {
    let tea = 350;
    let cake = 405;
    print!("Tea: ");
    print_line(tea);
    print!("Cake: ");
    print_line(cake);
    print!("Together: ");
    print_line(tea + cake);
}
