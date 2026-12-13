//! The `Dims` trait, implemented by `#[derive(Dims)]` (milestone 6). Given: not an exercise.

use crate::{Num, Tensor};

/// A struct whose `usize` fields name the dimensions of a tensor, in axis order.
///
/// ```ignore
/// #[derive(Dims)]
/// struct Image { channels: usize, height: usize, width: usize }
///
/// let img = Image { channels: 3, height: 32, width: 32 };
/// let t: Tensor<f32> = img.zeros();
/// assert_eq!(t.shape(), &[3, 32, 32]);
/// assert_eq!(Image::axis("height"), 1);
/// ```
///
/// The derive also adds two inherent items with the exact length in their type:
/// `const NAMES: [&'static str; N]` and `fn shape(&self) -> [usize; N]`.
pub trait Dims {
    /// The dimension names, in axis order.
    const NAMES: &'static [&'static str];

    /// The dimension sizes, in axis order.
    fn dims(&self) -> Vec<usize>;

    /// The axis number of the dimension called `name`. Panics if there is none.
    fn axis(name: &str) -> usize {
        Self::NAMES
            .iter()
            .position(|n| *n == name)
            .unwrap_or_else(|| panic!("no dimension named {name:?}; have {:?}", Self::NAMES))
    }

    /// A tensor of zeros with this shape.
    fn zeros<T: Num>(&self) -> Tensor<T> {
        Tensor::zeros(&self.dims())
    }
}
