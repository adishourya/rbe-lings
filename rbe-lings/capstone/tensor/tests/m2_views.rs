//! Milestone 2: views without copying. Run: `cargo test -p rbe-tensor --test m2_views`
//!
//! This test binary counts every heap allocation (see `rbe_alloc::CountingAlloc`) to check that
//! making a view allocates nothing.

use rbe_alloc::CountingAlloc;
use rbe_tensor::Tensor;

#[global_allocator]
static ALLOC: CountingAlloc<std::alloc::System> = CountingAlloc::new(std::alloc::System);

/// Runs `f` and returns how many allocations it made. Other test threads allocate too, so take
/// the smallest count over a few runs: code that allocates does so on every run.
fn allocations<R>(mut f: impl FnMut() -> R) -> usize {
    (0..20)
        .map(|_| {
            let before = ALLOC.allocations();
            let r = std::hint::black_box(f());
            let n = ALLOC.allocations() - before;
            drop(r);
            n
        })
        .min()
        .unwrap()
}

fn arange(shape: &[usize]) -> Tensor<i32> {
    let n: usize = shape.iter().product();
    Tensor::from_vec((0..n as i32).collect(), shape)
}

#[test]
fn the_counter_works() {
    assert!(allocations(|| vec![1u8; 10]) >= 1);
    assert_eq!(allocations(|| 1 + 1), 0);
}

#[test]
fn transpose_and_t() {
    let a = arange(&[2, 3]);
    let t = a.t();
    assert_eq!(t.shape(), &[3, 2]);
    assert_eq!(t.strides(), &[1, 3]);
    assert!(!t.is_contiguous());
    assert_eq!(t.as_slice(), None);
    assert!(t.shares_buffer(&a));
    assert_eq!(t.to_vec(), vec![0, 3, 1, 4, 2, 5]);
    assert_eq!(t[[2, 1]], a[[1, 2]]);
    assert_eq!(t.t(), a, "transposing twice gives the original back");

    let b = arange(&[2, 3, 4]);
    let bt = b.transpose(0, 2);
    assert_eq!(bt.shape(), &[4, 3, 2]);
    assert_eq!(bt[[3, 1, 0]], b[[0, 1, 3]]);
}

#[test]
#[should_panic(expected = "t()")]
fn t_needs_a_matrix() {
    arange(&[2, 3, 4]).t();
}

#[test]
fn permute() {
    let a = arange(&[2, 3, 4]);
    let p = a.permute(&[2, 0, 1]);
    assert_eq!(p.shape(), &[4, 2, 3]);
    assert_eq!(p.strides(), &[1, 12, 4]);
    for i in 0..2 {
        for j in 0..3 {
            for k in 0..4 {
                assert_eq!(p[[k, i, j]], a[[i, j, k]]);
            }
        }
    }
    assert_eq!(a.permute(&[0, 1, 2]), a);
    assert!(a.permute(&[0, 1, 2]).is_contiguous());
}

#[test]
#[should_panic(expected = "permutation")]
fn permute_rejects_repeats() {
    arange(&[2, 3]).permute(&[0, 0]);
}

#[test]
#[should_panic(expected = "permutation")]
fn permute_rejects_wrong_length() {
    arange(&[2, 3]).permute(&[1, 0, 2]);
}

#[test]
fn narrow_and_select() {
    let a = arange(&[3, 4]);
    let cols = a.narrow(1, 1, 2);
    assert_eq!(cols.shape(), &[3, 2]);
    assert_eq!(cols.to_vec(), vec![1, 2, 5, 6, 9, 10]);
    assert!(!cols.is_contiguous());
    assert!(cols.shares_buffer(&a));

    let rows = a.narrow(0, 1, 2);
    assert_eq!(rows.to_vec(), vec![4, 5, 6, 7, 8, 9, 10, 11]);
    assert!(
        rows.is_contiguous(),
        "whole rows stay contiguous, just offset"
    );
    assert_eq!(rows.as_slice(), Some(&[4, 5, 6, 7, 8, 9, 10, 11][..]));

    let row = a.select(0, 2);
    assert_eq!(row.shape(), &[4]);
    assert_eq!(row.to_vec(), vec![8, 9, 10, 11]);
    let col = a.select(1, 3);
    assert_eq!(col.shape(), &[3]);
    assert_eq!(col.to_vec(), vec![3, 7, 11]);

    // views of views
    let inner = a.narrow(0, 1, 2).narrow(1, 1, 2);
    assert_eq!(inner.to_vec(), vec![5, 6, 9, 10]);
    assert_eq!(inner.select(0, 1).select(0, 0).item(), 9);
    assert_eq!(a.t().narrow(0, 2, 1).to_vec(), vec![2, 6, 10]);

    let empty = a.narrow(1, 4, 0);
    assert_eq!(empty.shape(), &[3, 0]);
    assert!(empty.to_vec().is_empty());
}

#[test]
#[should_panic(expected = "out of bounds")]
fn narrow_out_of_bounds_panics() {
    arange(&[3, 4]).narrow(1, 3, 2);
}

#[test]
#[should_panic(expected = "out of bounds")]
fn select_out_of_bounds_panics() {
    arange(&[3, 4]).select(0, 3);
}

#[test]
fn unsqueeze_and_squeeze() {
    let a = arange(&[2, 3]);
    let u = a.unsqueeze(0);
    assert_eq!(u.shape(), &[1, 2, 3]);
    assert!(u.is_contiguous());
    assert_eq!(a.unsqueeze(1).shape(), &[2, 1, 3]);
    assert_eq!(a.unsqueeze(2).shape(), &[2, 3, 1]);
    assert_eq!(a.unsqueeze(1).to_vec(), a.to_vec());
    assert_eq!(a.unsqueeze(1)[[1, 0, 2]], 5);
    assert_eq!(a.unsqueeze(2).squeeze(2), a);
    assert_eq!(u.squeeze(0).shape(), &[2, 3]);
    assert_eq!(a.select(0, 1).unsqueeze(0).to_vec(), vec![3, 4, 5]);
}

#[test]
#[should_panic(expected = "squeeze")]
fn squeeze_needs_size_one() {
    arange(&[2, 3]).squeeze(0);
}

#[test]
fn contiguous_copies_only_when_needed() {
    let a = arange(&[3, 4]);
    let c = a.contiguous();
    assert!(c.shares_buffer(&a), "already contiguous: no copy");
    let t = a.t();
    let tc = t.contiguous();
    assert!(!tc.shares_buffer(&a));
    assert!(tc.is_contiguous());
    assert_eq!(tc.strides(), &[3, 1]);
    assert_eq!(tc, t);
}

#[test]
fn reshape() {
    let a = arange(&[2, 3, 4]);
    let r = a.reshape(&[6, 4]);
    assert_eq!(r.shape(), &[6, 4]);
    assert_eq!(r.strides(), &[4, 1]);
    assert!(r.shares_buffer(&a));
    assert_eq!(r.to_vec(), a.to_vec());
    assert_eq!(a.reshape(&[24]).to_vec(), a.to_vec());
    assert_eq!(a.reshape(&[2, 1, 12])[[1, 0, 5]], 17);

    // reshaping an offset view: the offset must carry over
    let rows = a.narrow(0, 1, 1).reshape(&[3, 4]);
    assert_eq!(rows.to_vec(), (12..24).collect::<Vec<_>>());

    // a non-contiguous tensor must be copied into row-major order first
    let t = arange(&[2, 3]).t();
    let rt = t.reshape(&[6]);
    assert_eq!(rt.to_vec(), vec![0, 3, 1, 4, 2, 5]);
    assert_eq!(Tensor::scalar(5).reshape(&[1, 1]).to_vec(), vec![5]);
}

#[test]
#[should_panic(expected = "reshape")]
fn reshape_wrong_size_panics() {
    arange(&[2, 3]).reshape(&[4]);
}

#[test]
fn views_allocate_nothing() {
    let a = Tensor::from_vec(vec![0.5f64; 4 * 5 * 6], &[4, 5, 6]);
    assert_eq!(allocations(|| a.clone()), 0, "clone");
    assert_eq!(allocations(|| a.transpose(0, 2)), 0, "transpose");
    assert_eq!(allocations(|| a.permute(&[1, 2, 0])), 0, "permute");
    assert_eq!(allocations(|| a.narrow(1, 1, 3)), 0, "narrow");
    assert_eq!(allocations(|| a.select(2, 4)), 0, "select");
    assert_eq!(allocations(|| a.unsqueeze(1)), 0, "unsqueeze");
    assert_eq!(allocations(|| a.unsqueeze(0).squeeze(0)), 0, "squeeze");
    assert_eq!(
        allocations(|| a.reshape(&[20, 6])),
        0,
        "reshape of a contiguous tensor"
    );
    assert_eq!(
        allocations(|| a.contiguous()),
        0,
        "contiguous of a contiguous tensor"
    );
    assert_eq!(
        allocations(|| a.select(0, 1).narrow(0, 1, 2).t()),
        0,
        "chained views"
    );
    assert!(
        allocations(|| a.transpose(0, 1).contiguous()) >= 1,
        "this one must copy"
    );
    let big = Tensor::from_vec(vec![1u8; 1 << 20], &[1024, 1024]);
    let before = ALLOC.bytes_allocated();
    let views: Vec<Tensor<u8>> = (0..100).map(|i| big.narrow(0, i, 10).t()).collect();
    assert!(
        ALLOC.bytes_allocated() - before < 1 << 20,
        "100 views of a 1 MiB tensor must not copy it"
    );
    assert!(views.iter().all(|v| v.shares_buffer(&big)));
}
