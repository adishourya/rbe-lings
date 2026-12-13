//! Milestone 3: elementwise ops and broadcasting. Run: `cargo test -p rbe-tensor --test m3_broadcast`

use rbe_tensor::{Tensor, broadcast_shapes};

fn t(data: &[f64], shape: &[usize]) -> Tensor<f64> {
    Tensor::from_vec(data.to_vec(), shape)
}

#[test]
fn broadcast_shape_rules() {
    assert_eq!(broadcast_shapes(&[2, 3], &[2, 3]), Some(vec![2, 3]));
    assert_eq!(broadcast_shapes(&[2, 3], &[3]), Some(vec![2, 3]));
    assert_eq!(broadcast_shapes(&[3], &[2, 3]), Some(vec![2, 3]));
    assert_eq!(broadcast_shapes(&[2, 1], &[1, 3]), Some(vec![2, 3]));
    assert_eq!(broadcast_shapes(&[2, 3, 1], &[4]), Some(vec![2, 3, 4]));
    assert_eq!(broadcast_shapes(&[], &[4, 5]), Some(vec![4, 5]));
    assert_eq!(broadcast_shapes(&[], &[]), Some(vec![]));
    assert_eq!(broadcast_shapes(&[0], &[1]), Some(vec![0]));
    assert_eq!(broadcast_shapes(&[5, 1, 4], &[3, 1]), Some(vec![5, 3, 4]));
    assert_eq!(broadcast_shapes(&[2, 3], &[4]), None);
    assert_eq!(broadcast_shapes(&[2, 3], &[3, 2]), None);
    assert_eq!(broadcast_shapes(&[0], &[2]), None);
}

#[test]
fn broadcast_to_is_a_stride_zero_view() {
    let row = t(&[1.0, 2.0, 3.0], &[3]);
    let b = row.broadcast_to(&[2, 3]);
    assert_eq!(b.shape(), &[2, 3]);
    assert_eq!(b.strides(), &[0, 1]);
    assert!(b.shares_buffer(&row));
    assert_eq!(b.to_vec(), vec![1.0, 2.0, 3.0, 1.0, 2.0, 3.0]);

    let col = t(&[1.0, 2.0], &[2, 1]);
    let c = col.broadcast_to(&[2, 3]);
    assert_eq!(c.strides(), &[1, 0]);
    assert_eq!(c.to_vec(), vec![1.0, 1.0, 1.0, 2.0, 2.0, 2.0]);

    let s = Tensor::scalar(7.0).broadcast_to(&[2, 2]);
    assert_eq!(s.to_vec(), vec![7.0; 4]);
    assert_eq!(row.broadcast_to(&[3]), row);
}

#[test]
#[should_panic(expected = "cannot broadcast")]
fn broadcast_to_rejects_bad_shapes() {
    t(&[1.0, 2.0, 3.0], &[3]).broadcast_to(&[3, 2]);
}

#[test]
#[should_panic(expected = "cannot broadcast")]
fn broadcast_to_cannot_drop_axes() {
    Tensor::<f64>::zeros(&[1, 3]).broadcast_to(&[3]);
}

#[test]
fn map_and_zip_map() {
    let a = t(&[1.0, -2.0, 3.0, -4.0], &[2, 2]);
    assert_eq!(a.map(|x: f64| x.abs()).to_vec(), vec![1.0, 2.0, 3.0, 4.0]);
    let as_int: Tensor<i32> = a.map(|x| x as i32);
    assert_eq!(as_int.to_vec(), vec![1, -2, 3, -4]);
    let flags = a.zip_map(&t(&[0.0, 0.0], &[2]), |x, y| x > y);
    assert_eq!(flags.to_vec(), vec![true, false, true, false]);
    // map on a view walks it in logical order
    assert_eq!(
        a.t().map(|x| x * 10.0).to_vec(),
        vec![10.0, 30.0, -20.0, -40.0]
    );
}

#[test]
fn same_shape_arithmetic() {
    let a = t(&[1.0, 2.0, 3.0, 4.0], &[2, 2]);
    let b = t(&[10.0, 20.0, 30.0, 40.0], &[2, 2]);
    assert_eq!((&a + &b).to_vec(), vec![11.0, 22.0, 33.0, 44.0]);
    assert_eq!((&b - &a).to_vec(), vec![9.0, 18.0, 27.0, 36.0]);
    assert_eq!((&a * &b).to_vec(), vec![10.0, 40.0, 90.0, 160.0]);
    assert_eq!((&b / &a).to_vec(), vec![10.0; 4]);
    assert_eq!((-&a).to_vec(), vec![-1.0, -2.0, -3.0, -4.0]);
    // the operands are borrowed, so still usable; owned forms work too
    assert_eq!((a.clone() + b.clone()).to_vec(), (&a + &b).to_vec());
    assert_eq!((&a + b.clone()).shape(), &[2, 2]);
    assert_eq!((a.clone() * &b).to_vec(), (&a * &b).to_vec());
}

#[test]
fn scalar_arithmetic() {
    let a = t(&[1.0, 2.0, 3.0], &[3]);
    assert_eq!((&a * 2.0).to_vec(), vec![2.0, 4.0, 6.0]);
    assert_eq!((&a + 1.0).to_vec(), vec![2.0, 3.0, 4.0]);
    assert_eq!((&a - 1.0).to_vec(), vec![0.0, 1.0, 2.0]);
    assert_eq!((&a / 2.0).to_vec(), vec![0.5, 1.0, 1.5]);
    assert_eq!((2.0 * &a).to_vec(), vec![2.0, 4.0, 6.0]);
    assert_eq!((10.0 - &a).to_vec(), vec![9.0, 8.0, 7.0]);
    assert_eq!((a.clone() * 3.0).to_vec(), vec![3.0, 6.0, 9.0]);
    let i = Tensor::from_vec(vec![7i32, 8, 9], &[3]);
    assert_eq!((&i / 2).to_vec(), vec![3, 4, 4]);
    assert_eq!((1i32 - &i).to_vec(), vec![-6, -7, -8]);
    let f = Tensor::from_vec(vec![1.5f32], &[1]);
    assert_eq!((&f * 2.0f32).to_vec(), vec![3.0f32]);
}

#[test]
fn broadcasting_arithmetic() {
    let m = t(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]);
    let row = t(&[10.0, 20.0, 30.0], &[3]);
    let col = t(&[100.0, 200.0], &[2, 1]);
    assert_eq!(
        (&m + &row).to_vec(),
        vec![11.0, 22.0, 33.0, 14.0, 25.0, 36.0]
    );
    assert_eq!(
        (&m + &col).to_vec(),
        vec![101.0, 102.0, 103.0, 204.0, 205.0, 206.0]
    );
    // both sides broadcast: [2, 1] with [3] gives [2, 3]
    let outer = &col * &row;
    assert_eq!(outer.shape(), &[2, 3]);
    assert_eq!(
        outer.to_vec(),
        vec![1000.0, 2000.0, 3000.0, 2000.0, 4000.0, 6000.0]
    );
    let s = &m - &Tensor::scalar(1.0);
    assert_eq!(s.shape(), &[2, 3]);
    assert_eq!(s.to_vec(), vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    // views as operands
    assert_eq!((&m.t() + &col.t()).shape(), &[3, 2]);
    assert_eq!(
        (&m.t() + &col.t()).to_vec(),
        vec![101.0, 204.0, 102.0, 205.0, 103.0, 206.0]
    );
    // the result is a fresh contiguous tensor, not a view of either input
    let r = &m + &row;
    assert!(r.is_contiguous() && !r.shares_buffer(&m));
}

#[test]
#[should_panic(expected = "shape mismatch")]
fn mismatched_shapes_panic() {
    let _ = &t(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]) + &t(&[1.0, 2.0], &[2]);
}

#[test]
#[should_panic(expected = "[2, 3]")]
fn mismatch_message_names_the_shapes() {
    let _ = &Tensor::<f64>::zeros(&[2, 3]) * &Tensor::<f64>::zeros(&[3, 2]);
}
