//! Milestone 1: storage, shape and strides. Run: `cargo test -p rbe-tensor --test m1_storage`

use rbe_tensor::{MAX_DIMS, Tensor, row_major_strides};

#[test]
fn strides_are_row_major() {
    assert_eq!(row_major_strides(&[2, 3, 4]), [12, 4, 1, 0, 0, 0]);
    assert_eq!(row_major_strides(&[5]), [1, 0, 0, 0, 0, 0]);
    assert_eq!(row_major_strides(&[]), [0; MAX_DIMS]);
    assert_eq!(row_major_strides(&[2, 1, 3]), [3, 3, 1, 0, 0, 0]);
    assert_eq!(
        row_major_strides(&[1, 2, 3, 4, 5, 6]),
        [720, 360, 120, 30, 6, 1]
    );
}

#[test]
#[should_panic(expected = "at most")]
fn too_many_dims_panics() {
    row_major_strides(&[1; MAX_DIMS + 1]);
}

#[test]
fn from_vec_keeps_data_and_shape() {
    let t = Tensor::from_vec((0..24).collect::<Vec<i32>>(), &[2, 3, 4]);
    assert_eq!(t.shape(), &[2, 3, 4]);
    assert_eq!(t.strides(), &[12, 4, 1]);
    assert_eq!(t.ndim(), 3);
    assert_eq!(t.numel(), 24);
    assert!(t.is_contiguous());
    assert_eq!(t.to_vec(), (0..24).collect::<Vec<i32>>());
}

#[test]
#[should_panic(expected = "from_vec")]
fn from_vec_wrong_length_panics() {
    let _ = Tensor::from_vec(vec![1.0f32; 5], &[2, 3]);
}

#[test]
fn indexing_follows_strides() {
    let t = Tensor::from_vec((0..24).collect::<Vec<i64>>(), &[2, 3, 4]);
    // element [i, j, k] of a row-major [2, 3, 4] tensor is 12i + 4j + k
    for i in 0..2 {
        for j in 0..3 {
            for k in 0..4 {
                let want = (12 * i + 4 * j + k) as i64;
                assert_eq!(t[[i, j, k]], want);
                assert_eq!(t[&[i, j, k][..]], want);
                assert_eq!(t.get(&[i, j, k]), Some(&want));
                assert_eq!(t.offset_of(&[i, j, k]), Some(12 * i + 4 * j + k));
            }
        }
    }
}

#[test]
fn get_rejects_bad_indices() {
    let t = Tensor::from_vec(vec![1.0f64, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]);
    assert_eq!(t.get(&[2, 0]), None, "row out of bounds");
    assert_eq!(t.get(&[0, 3]), None, "column out of bounds");
    assert_eq!(t.get(&[1]), None, "too few indices");
    assert_eq!(t.get(&[1, 1, 0]), None, "too many indices");
    assert_eq!(t.offset_of(&[1, 3]), None);
    assert_eq!(t.get(&[1, 2]), Some(&6.0));
}

#[test]
#[should_panic(expected = "out of bounds")]
fn index_out_of_bounds_panics() {
    let t = Tensor::<f32>::zeros(&[2, 2]);
    let _ = t[[0, 2]];
}

#[test]
fn zeros_full_scalar() {
    let z = Tensor::<f32>::zeros(&[3, 2]);
    assert_eq!(z.shape(), &[3, 2]);
    assert_eq!(z.to_vec(), vec![0.0; 6]);

    let f = Tensor::full(&[2, 2, 2], 7i32);
    assert_eq!(f.to_vec(), vec![7; 8]);
    assert_eq!(f[[1, 1, 1]], 7);

    let s = Tensor::scalar(2.5f64);
    assert_eq!(s.ndim(), 0);
    assert_eq!(s.shape(), &[] as &[usize]);
    assert_eq!(s.numel(), 1);
    assert_eq!(s[[]], 2.5);
    assert_eq!(s.to_vec(), vec![2.5]);
    assert_eq!(s.item(), 2.5);
    assert_eq!(Tensor::from_vec(vec![4i64], &[1, 1]).item(), 4);
}

#[test]
#[should_panic(expected = "item")]
fn item_needs_one_element() {
    Tensor::from_vec(vec![1, 2], &[2]).item();
}

#[test]
fn empty_tensors() {
    let e = Tensor::<f32>::zeros(&[3, 0, 2]);
    assert_eq!(e.numel(), 0);
    assert!(e.to_vec().is_empty());
    assert!(e.is_contiguous());
    assert_eq!(e.as_slice(), Some(&[][..]));
    assert_eq!(e.get(&[0, 0, 0]), None);
    let e2 = Tensor::<i32>::from_vec(vec![], &[0]);
    assert_eq!(e2.shape(), &[0]);
}

#[test]
fn as_slice_of_contiguous() {
    let t = Tensor::from_vec(vec![1, 2, 3, 4, 5, 6], &[3, 2]);
    assert_eq!(t.as_slice(), Some(&[1, 2, 3, 4, 5, 6][..]));
}

#[test]
fn clone_shares_the_buffer() {
    let t = Tensor::from_vec(vec![1.0f32; 16], &[4, 4]);
    let u = t.clone();
    assert!(t.shares_buffer(&u));
    assert_eq!(t, u);
    let other = Tensor::from_vec(vec![1.0f32; 16], &[4, 4]);
    assert!(!t.shares_buffer(&other));
    assert_eq!(t, other, "equal contents compare equal");
    let reshaped = Tensor::from_vec(vec![1.0f32; 16], &[2, 8]);
    assert_ne!(t, reshaped, "same data, different shape");
}

#[test]
fn debug_shows_shape_and_data() {
    let t = Tensor::from_vec(vec![1, 2, 3, 4], &[2, 2]);
    let s = format!("{t:?}");
    assert!(s.contains("[2, 2]") && s.contains("[1, 2, 3, 4]"), "{s}");
}
