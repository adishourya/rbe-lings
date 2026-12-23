const COLDEST: f64 = -273.15;

pub struct Temperature {
    degrees: f64,
}

impl Temperature {
    pub fn new(degrees: f64) -> Self {
        if degrees < COLDEST {
            return Self { degrees: COLDEST };
        }
        Self { degrees }
    }

    pub fn set(&mut self, degrees: f64) {
        if degrees >= COLDEST {
            self.degrees = degrees;
        }
    }

    pub fn celsius(&self) -> f64 {
        self.degrees
    }
}
