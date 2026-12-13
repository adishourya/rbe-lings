//! Milestone 6: `#[derive(Dims)]`. Run: `cargo test -p rbe-tensor --test m6_dims`
//!
//! You edit `tensor-derive/src/lib.rs`; this test uses the derive through `rbe_tensor::Dims`.
//! To see what your macro generates: `cargo expand` if you have it, or temporarily make
//! `derive_dims` `eprintln!("{}", tokens)` before returning.

// Until your derive reads the fields, the compiler sees them as unused.
#![allow(dead_code)]

use rbe_tensor::{Dims, Tensor};

#[derive(Dims)]
struct Image {
    channels: usize,
    height: usize,
    width: usize,
}

#[derive(Dims, Debug)]
struct Batch {
    #[dims(name = "N")]
    size: usize,
    #[dims(skip)]
    label: String,
    #[dims(name = "C")]
    channels: usize,
    #[dims(skip, name = "ignored")]
    _scale: f64,
    features: usize,
}

#[derive(Dims)]
struct Sequence<T: Clone>
where
    T: Default,
{
    len: usize,
    #[dims(skip)]
    _pad: T,
}

#[derive(Dims)]
struct Empty {}

/// The length of an array, read from its type.
fn len_of<const N: usize, T>(_: [T; N]) -> usize {
    N
}

#[test]
fn inherent_names_and_shape() {
    let img = Image {
        channels: 3,
        height: 32,
        width: 24,
    };
    assert_eq!(Image::NAMES[..], ["channels", "height", "width"]);
    assert_eq!(img.shape()[..], [3, 32, 24]);
    assert_eq!(len_of(img.shape()), 3, "shape() returns a [usize; 3]");
    assert_eq!(len_of(Image::NAMES), 3, "NAMES is a [&str; 3]");
}

#[test]
fn the_trait_impl() {
    let img = Image {
        channels: 1,
        height: 2,
        width: 5,
    };
    assert_eq!(<Image as Dims>::NAMES, &["channels", "height", "width"]);
    assert_eq!(img.dims(), vec![1, 2, 5]);
    assert_eq!(Image::axis("height"), 1);
    assert_eq!(Image::axis("width"), 2);
    let t: Tensor<f32> = img.zeros();
    assert_eq!(t.shape(), &[1, 2, 5]);
}

#[test]
fn skip_and_rename() {
    let b = Batch {
        size: 8,
        label: "train".into(),
        channels: 3,
        _scale: 0.5,
        features: 10,
    };
    assert_eq!(Batch::NAMES[..], ["N", "C", "features"]);
    assert_eq!(b.shape()[..], [8, 3, 10]);
    assert_eq!(b.dims(), vec![8, 3, 10]);
    assert_eq!(Batch::axis("C"), 1);
    assert_eq!(b.label, "train");
    assert!(
        format!("{b:?}").contains("train"),
        "other derives still work"
    );
}

#[test]
fn generic_struct() {
    let s = Sequence {
        len: 7,
        _pad: String::new(),
    };
    assert_eq!(Sequence::<String>::NAMES[..], ["len"]);
    assert_eq!(s.shape()[..], [7]);
    assert_eq!(s.dims(), vec![7]);
    assert_eq!(<Sequence<u8> as Dims>::NAMES, &["len"]);
}

#[test]
fn no_dimensions() {
    assert_eq!(len_of(Empty::NAMES), 0);
    assert!(Empty {}.dims().is_empty());
    let t: Tensor<i32> = Empty {}.zeros();
    assert_eq!(t.ndim(), 0);
}

#[test]
fn names_drive_reductions() {
    let img = Image {
        channels: 2,
        height: 2,
        width: 3,
    };
    let t = Tensor::from_vec((0..12).map(|x| x as f64).collect(), &img.dims());
    let per_channel = t
        .sum_axis(Image::axis("width"), false)
        .sum_axis(Image::axis("height"), false);
    assert_eq!(per_channel.to_vec(), vec![15.0, 51.0]);
}

#[test]
#[should_panic(expected = "no dimension named")]
fn unknown_axis_panics() {
    Image::axis("depth");
}
