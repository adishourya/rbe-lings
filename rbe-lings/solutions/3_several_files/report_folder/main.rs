mod report;

fn main() {
    report::monthly::print(12000);
    report::yearly::print(12000);
    report::print_month(12000); // the shorter way in
}
