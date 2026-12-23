use crate::money::print_row;

pub fn print(monday: i32, tuesday: i32, wednesday: i32) {
    print!("{:<5}", "Mon");
    print_row(monday);
    print!("{:<5}", "Tue");
    print_row(tuesday);
    print!("{:<5}", "Wed");
    print_row(wednesday);
    print!("{:<5}", "Total");
    print_row(monday + tuesday + wednesday);
}
