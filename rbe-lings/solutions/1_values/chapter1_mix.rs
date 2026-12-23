const VAT_PERCENT: i32 = 21;

fn main() {
    let net = 4000;
    let vat = net * VAT_PERCENT / 100;
    let gross = net + vat;

    println!("{:<6}{:>5}.{:02}", "Net:", net / 100, net % 100);
    println!("{:<6}{:>5}.{:02}", "VAT:", vat / 100, vat % 100);
    println!("{:<6}{:>5}.{:02}", "Gross:", gross / 100, gross % 100);
}
