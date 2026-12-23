// You borrow money and pay back a fixed amount each month. At the end of each month, before you
// pay, 1 percent interest is added to the debt (whole cents, drop the rest).
//
// Borrow 100000, pay 30000 a month:
//     month 1: 100000 + 1000 = 101000, pay 30000, left 71000
//     month 2:  71000 +  710 =  71710, pay 30000, left 41710
//     month 3:  41710 +  417 =  42127, pay 30000, left 12127
//     month 4:  12127 +  121 =  12248, pay 12248, left 0
//
// TODO: write `repay(debt, monthly)`. It gives back a tuple: the number of months, and everything
// you paid. For the example that's (4, 102248).
// If `monthly` doesn't even cover the interest of the first month, the debt never ends: give back
// (0, 0) right away. (Paying exactly the interest isn't enough either.)

fn main() {
    let (months, paid) = repay(100000, 30000);
    println!("{months} months, {}.{:02} euro", paid / 100, paid % 100);
}
