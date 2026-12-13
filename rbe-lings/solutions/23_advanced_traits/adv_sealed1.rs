mod audio {
    // `pub` so it can appear in `Sample`'s bounds, but the module is private: code outside
    // `audio` can't name `Sealed`, so it can't implement it, so it can't implement `Sample`.
    mod private {
        pub trait Sealed {}
        impl Sealed for i16 {}
        impl Sealed for u8 {}
        impl Sealed for f32 {}
    }

    pub trait Sample: private::Sealed + Copy {
        const SILENCE: Self;
        // Map this sample to -1.0..=1.0.
        fn to_f32(self) -> f32;
    }

    impl Sample for i16 {
        const SILENCE: i16 = 0;
        fn to_f32(self) -> f32 {
            f32::from(self) / 32768.0
        }
    }

    impl Sample for u8 {
        const SILENCE: u8 = 128;
        fn to_f32(self) -> f32 {
            (f32::from(self) - 128.0) / 128.0
        }
    }

    impl Sample for f32 {
        const SILENCE: f32 = 0.0;
        fn to_f32(self) -> f32 {
            self
        }
    }

    pub fn silence<S: Sample>(n: usize) -> Vec<S> {
        vec![S::SILENCE; n]
    }

    pub fn peak<S: Sample>(samples: &[S]) -> f32 {
        samples.iter().map(|s| s.to_f32().abs()).fold(0.0, f32::max)
    }
}

use audio::{Sample, peak, silence};

fn main() {
    let cd: [i16; 4] = [0, 16384, -32768, 100];
    println!("peak {}", peak(&cd));
    println!("{:?}", silence::<u8>(3));
    println!("{}", 0.5f32.to_f32());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks() {
        assert_eq!(peak(&[0i16, 16384, -8192]), 0.5);
        assert_eq!(peak(&[-32768i16]), 1.0);
        assert_eq!(peak(&[128u8, 192, 128]), 0.5);
        assert_eq!(peak(&[0.25f32, -0.75]), 0.75);
        assert_eq!(peak::<f32>(&[]), 0.0);
    }

    #[test]
    fn silence_is_silent() {
        assert_eq!(peak(&silence::<u8>(4)), 0.0);
        assert_eq!(silence::<i16>(2), [0, 0]);
    }
}
