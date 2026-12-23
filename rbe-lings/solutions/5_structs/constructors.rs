#[derive(Debug)]
struct Time {
    hours: i32,
    minutes: i32,
}

impl Time {
    fn new(hours: i32, minutes: i32) -> Self {
        Self::from_minutes(hours * 60 + minutes)
    }

    fn from_minutes(minutes: i32) -> Self {
        Self {
            hours: minutes / 60,
            minutes: minutes % 60,
        }
    }

    fn midnight() -> Self {
        Self::new(0, 0)
    }

    fn show(&self) -> String {
        format!("{:02}:{:02}", self.hours, self.minutes)
    }
}

fn main() {
    println!("{}", Time::new(1, 75).show());
    println!("{}", Time::from_minutes(135).show());
    println!("{:?}", Time::midnight());
}
