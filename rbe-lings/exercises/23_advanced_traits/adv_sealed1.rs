// GOAL
//   Practise the sealed-trait pattern (a public trait with a supertrait in a private module), so
//   only this module can add implementors, while everyone can use it as a bound.
//
//   `audio::Sample` describes the sample formats an audio library supports: `i16` (CD audio), `u8`
//   (old 8-bit WAV, silence at 128) and `f32` (silence at 0.0, full scale ±1.0). The library
//   relies on knowing every format, so outsiders must not add their own.
//
// DO
//   1. Seal `Sample`: add a module `private` inside `audio` with a `pub trait Sealed {}`, make it
//      a supertrait of `Sample`, and implement it for the three formats.
//   2. With the seal in place, `impl audio::Sample for u32` at the bottom no longer compiles.
//      Delete it: that's the seal working.
//   3. Write `peak`, the largest absolute value among the samples, as an `f32` in 0..=1 (0 for no
//      samples), using only what the trait provides.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   peak 1
//   [128, 128, 128]
//   0.5
//
// `rbe` also runs the tests at the bottom of this file.

mod audio {
    pub trait Sample: Copy {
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
        todo!()
    }
}

use audio::{Sample, peak, silence};

impl audio::Sample for u32 {
    const SILENCE: u32 = 1 << 31;
    fn to_f32(self) -> f32 {
        (self as f32 - 2147483648.0) / 2147483648.0
    }
}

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
