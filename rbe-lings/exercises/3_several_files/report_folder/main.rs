// Four files: main.rs, report.rs, report/monthly.rs and report/yearly.rs.
//
// TODO: don't change `main`. Finish report.rs, and look at what the two files in the folder still
// need.

mod report;

fn main() {
    report::monthly::print(12000);
    report::yearly::print(12000);
    report::print_month(12000); // the shorter way in
}
