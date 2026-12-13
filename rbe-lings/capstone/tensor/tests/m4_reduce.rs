//! Milestone 4: reductions. Run: `cargo test -p rbe-tensor --test m4_reduce`

use rbe_tensor::Tensor;

fn arange(shape: &[usize]) -> Tensor<f64> {
    let n: usize = shape.iter().product();
    Tensor::from_vec((0..n).map(|x| x as f64).collect(), shape)
}

#[test]
fn whole_tensor() {
    let a = arange(&[2, 3]);
    assert_eq!(a.sum(), 15.0);
    assert_eq!(a.mean(), 2.5);
    assert_eq!(a.max(), 5.0);
    let n = Tensor::from_vec(vec![-3, -1, -7], &[3]);
    assert_eq!(n.max(), -1, "max must not start from zero");
    assert_eq!(n.sum(), -11);
    assert_eq!(Tensor::<f32>::zeros(&[0]).sum(), 0.0);
    assert_eq!(Tensor::scalar(4i64).sum(), 4);
    // on a view: only the viewed elements count
    assert_eq!(
        arange(&[3, 4]).narrow(1, 1, 2).sum(),
        (1 + 2 + 5 + 6 + 9 + 10) as f64
    );
    assert_eq!(arange(&[3, 4]).t().max(), 11.0);
}

#[test]
#[should_panic(expected = "empty")]
fn max_of_empty_panics() {
    Tensor::<f64>::zeros(&[2, 0]).max();
}

#[test]
#[should_panic(expected = "empty")]
fn mean_of_empty_panics() {
    Tensor::<f64>::zeros(&[0]).mean();
}

#[test]
fn sum_axis() {
    let a = arange(&[2, 3]); // [[0, 1, 2], [3, 4, 5]]
    let s0 = a.sum_axis(0, false);
    assert_eq!(s0.shape(), &[3]);
    assert_eq!(s0.to_vec(), vec![3.0, 5.0, 7.0]);
    let s1 = a.sum_axis(1, false);
    assert_eq!(s1.shape(), &[2]);
    assert_eq!(s1.to_vec(), vec![3.0, 12.0]);
    let k1 = a.sum_axis(1, true);
    assert_eq!(k1.shape(), &[2, 1]);
    assert_eq!(k1.to_vec(), vec![3.0, 12.0]);
    assert_eq!(a.sum_axis(0, true).shape(), &[1, 3]);
    // 1-D down to a scalar
    let v = arange(&[4]).sum_axis(0, false);
    assert_eq!(v.shape(), &[] as &[usize]);
    assert_eq!(v.item(), 6.0);
}

#[test]
fn sum_axis_3d_matches_brute_force() {
    let a = arange(&[2, 3, 4]);
    for axis in 0..3 {
        let s = a.sum_axis(axis, false);
        let mut shape = a.shape().to_vec();
        shape.remove(axis);
        assert_eq!(s.shape(), &shape[..]);
        for i in 0..2 {
            for j in 0..3 {
                for k in 0..4 {
                    let idx = [i, j, k];
                    if idx[axis] != 0 {
                        continue;
                    }
                    let mut want = 0.0;
                    for x in 0..a.shape()[axis] {
                        let mut full = idx;
                        full[axis] = x;
                        want += a[full];
                    }
                    let mut out: Vec<usize> = idx.to_vec();
                    out.remove(axis);
                    assert_eq!(s[&out[..]], want, "axis {axis} at {idx:?}");
                }
            }
        }
    }
}

#[test]
fn keepdim_broadcasts_back() {
    // normalise each row to sum 1: the whole point of keepdim
    let a = Tensor::from_vec(vec![1.0, 3.0, 2.0, 2.0, 6.0, 0.0], &[2, 3]);
    let rows = a.sum_axis(1, true);
    let n = &a / &rows;
    assert_eq!(n.sum_axis(1, false).to_vec(), vec![1.0, 1.0]);
    // subtract the column mean
    let centered = &a - &a.mean_axis(0, true);
    assert_eq!(centered.sum_axis(0, false).to_vec(), vec![0.0, 0.0, 0.0]);
}

#[test]
fn mean_and_max_axis() {
    let a = Tensor::from_vec(vec![1.0, 9.0, 2.0, 4.0, -5.0, 6.0], &[2, 3]);
    assert_eq!(a.mean_axis(0, false).to_vec(), vec![2.5, 2.0, 4.0]);
    assert_eq!(a.mean_axis(1, true).to_vec(), vec![4.0, 5.0 / 3.0]);
    assert_eq!(a.max_axis(0, false).to_vec(), vec![4.0, 9.0, 6.0]);
    assert_eq!(a.max_axis(1, false).to_vec(), vec![9.0, 6.0]);
    assert_eq!(a.max_axis(1, true).shape(), &[2, 1]);
    let neg = Tensor::from_vec(vec![-5, -2, -9, -1], &[2, 2]);
    assert_eq!(neg.max_axis(1, false).to_vec(), vec![-2, -1]);
}

#[test]
fn reductions_on_views() {
    let a = arange(&[3, 4]);
    let t = a.t(); // [4, 3]
    assert_eq!(t.sum_axis(0, false).to_vec(), a.sum_axis(1, false).to_vec());
    assert_eq!(t.sum_axis(1, false).to_vec(), a.sum_axis(0, false).to_vec());
    assert_eq!(t.max_axis(0, false).to_vec(), vec![3.0, 7.0, 11.0]);
    let b = Tensor::from_vec(vec![1.0, 2.0], &[2]).broadcast_to(&[3, 2]);
    assert_eq!(b.sum_axis(0, false).to_vec(), vec![3.0, 6.0]);
}

#[test]
fn reduce_axis_with_a_custom_lane_function() {
    let a = Tensor::from_vec(vec![3, 1, 2, 9, 8, 7], &[2, 3]);
    let lens = a.reduce_axis(1, false, |lane| lane.len() as i32);
    assert_eq!(lens.to_vec(), vec![3, 3]);
    let firsts = a.reduce_axis(0, false, |lane| lane[0]);
    assert_eq!(firsts.to_vec(), vec![3, 1, 2]);
    let lasts = a.reduce_axis(1, true, |lane| *lane.last().unwrap());
    assert_eq!(lasts.to_vec(), vec![2, 7]);
}

#[test]
fn empty_axis() {
    let e = Tensor::<f64>::zeros(&[3, 0]);
    let s = e.sum_axis(1, false);
    assert_eq!(s.shape(), &[3]);
    assert_eq!(s.to_vec(), vec![0.0; 3]);
    assert_eq!(e.sum_axis(0, false).shape(), &[0]);
}

#[test]
#[should_panic(expected = "empty")]
fn max_of_empty_axis_panics() {
    Tensor::<f64>::zeros(&[3, 0]).max_axis(1, false);
}

#[test]
#[should_panic(expected = "out of range")]
fn bad_axis_panics() {
    arange(&[2, 3]).sum_axis(2, false);
}
