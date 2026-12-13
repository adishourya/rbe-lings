//! Milestone 1: storage, shape and strides.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

use std::fmt;
use std::ops::Index;
use std::sync::Arc;

/// The most dimensions a tensor can have. Shape and strides live in fixed-size arrays inside the
/// `Tensor`, so making a view (milestone 2) never allocates.
pub const MAX_DIMS: usize = 6;

/// An n-dimensional array: a shared buffer plus a description of how to walk it.
///
/// Element `[i0, i1, ..., ik]` lives at `data[offset + i0 * strides[0] + ... + ik * strides[k]]`.
/// Only the first `ndim` entries of `shape` and `strides` are meaningful; the rest are 0.
pub struct Tensor<T> {
    pub(crate) data: Arc<[T]>,
    pub(crate) offset: usize,
    pub(crate) ndim: usize,
    pub(crate) shape: [usize; MAX_DIMS],
    pub(crate) strides: [usize; MAX_DIMS],
}

// Written by hand rather than derived: `#[derive(Clone)]` would demand `T: Clone`, but cloning a
// tensor only bumps the `Arc`'s reference count and never clones an element.
impl<T> Clone for Tensor<T> {
    fn clone(&self) -> Self {
        Tensor {
            data: Arc::clone(&self.data),
            offset: self.offset,
            ndim: self.ndim,
            shape: self.shape,
            strides: self.strides,
        }
    }
}

/// The row-major ("C order") strides of `shape`: the last axis has stride 1, and each axis'
/// stride is the product of the sizes of all axes after it. Entries past `shape.len()` are 0.
///
/// `[2, 3, 4]` → `[12, 4, 1, 0, 0, 0]`. Panics if `shape` has more than `MAX_DIMS` axes.
pub fn row_major_strides(shape: &[usize]) -> [usize; MAX_DIMS] {
    // TODO: start with `[0; MAX_DIMS]`, walk the axes from last to first keeping a running
    //       product of the sizes (1 to begin with). Assert `shape.len() <= MAX_DIMS` ("at most ...").
    todo!()
}

/// Steps `index` to the next multi-index in row-major order within `shape`, like an odometer:
/// the last axis turns fastest and carries into the one before it. Returns `false` (leaving
/// `index` all zeros) once it wraps around past the last index.
pub(crate) fn next_index(index: &mut [usize], shape: &[usize]) -> bool {
    // TODO: add 1 to the last axis; if it reaches its size, reset it to 0 and carry into the
    //       axis before. Return false when the carry falls off the front.
    todo!()
}

impl<T> Tensor<T> {
    /// Builds a tensor over `data` from a layout. Given: the views of milestone 2 use it.
    pub(crate) fn from_parts(
        data: Arc<[T]>,
        offset: usize,
        shape: &[usize],
        strides: &[usize],
    ) -> Self {
        assert!(shape.len() <= MAX_DIMS, "at most {MAX_DIMS} dimensions");
        assert_eq!(shape.len(), strides.len());
        let mut t = Tensor {
            data,
            offset,
            ndim: shape.len(),
            shape: [0; MAX_DIMS],
            strides: [0; MAX_DIMS],
        };
        t.shape[..shape.len()].copy_from_slice(shape);
        t.strides[..strides.len()].copy_from_slice(strides);
        t
    }

    /// The size of each axis.
    pub fn shape(&self) -> &[usize] {
        &self.shape[..self.ndim]
    }

    /// How far (in elements) one step along each axis moves in the buffer.
    pub fn strides(&self) -> &[usize] {
        &self.strides[..self.ndim]
    }

    /// The number of axes (0 for a scalar).
    pub fn ndim(&self) -> usize {
        self.ndim
    }

    /// The number of elements: the product of the shape (1 for a scalar, 0 if any axis is 0).
    pub fn numel(&self) -> usize {
        self.shape().iter().product()
    }

    /// True if `self` and `other` are views of the same buffer.
    pub fn shares_buffer(&self, other: &Tensor<T>) -> bool {
        Arc::ptr_eq(&self.data, &other.data)
    }

    /// True if the elements, in row-major order, sit one after another in the buffer, i.e.
    /// `data[offset..offset + numel]`. Axes of size 1 never move, so their stride doesn't
    /// matter; an empty tensor is contiguous.
    pub fn is_contiguous(&self) -> bool {
        // TODO: compare `strides()` with `row_major_strides(shape())`, ignoring axes of size 1;
        //       an empty tensor (numel 0) counts as contiguous.
        todo!()
    }

    /// The elements as one slice, if the tensor is contiguous; `None` otherwise.
    pub fn as_slice(&self) -> Option<&[T]> {
        // TODO: `Some(&self.data[self.offset..self.offset + numel])` when contiguous. Careful: an
        //       empty tensor's offset can point past the end of the buffer, so return `Some(&[])` for it.
        todo!()
    }

    /// The buffer position of the element at `index`, or `None` if `index` has the wrong number
    /// of axes or is out of bounds along any of them.
    pub fn offset_of(&self, index: &[usize]) -> Option<usize> {
        // TODO: `None` unless `index.len() == ndim` and every index is below its axis size;
        //       otherwise `offset + Σ index[i] * strides[i]`.
        todo!()
    }

    /// A reference to the element at `index`, or `None` if it is out of bounds.
    pub fn get(&self, index: &[usize]) -> Option<&T> {
        // TODO: use `offset_of`.
        todo!()
    }
}

impl<T: Copy> Tensor<T> {
    /// A tensor owning `data`, laid out row-major with the given `shape`.
    ///
    /// Panics if `data.len()` isn't the product of `shape`, or if `shape` has more than
    /// `MAX_DIMS` axes. An empty `shape` makes a scalar (one element).
    pub fn from_vec(data: Vec<T>, shape: &[usize]) -> Self {
        // TODO: check `data.len()` against the product of `shape` (the panic message must contain
        //       "from_vec"), then build it with `Tensor::from_parts(Arc::from(data), 0, shape, strides)`
        //       using the first `shape.len()` row-major strides.
        todo!()
    }

    /// A tensor of the given shape with every element equal to `value`.
    pub fn full(shape: &[usize], value: T) -> Self {
        // TODO: `vec![value; n]` and `from_vec`.
        todo!()
    }

    /// A 0-dimensional tensor holding one value.
    pub fn scalar(value: T) -> Self {
        // TODO: a tensor of shape `&[]` holding one element.
        todo!()
    }

    /// The elements in logical row-major order, whatever the strides.
    pub fn to_vec(&self) -> Vec<T> {
        // TODO: fast path: `as_slice()`. Otherwise walk every multi-index with `next_index`
        //       (start from all zeros in a `[0; MAX_DIMS]` array, so this allocates only the result) and
        //       push `data[offset + Σ index[i] * strides[i]]`. A 0-d tensor has exactly one element.
        todo!()
    }

    /// The only element of a one-element tensor (any shape). Panics otherwise.
    pub fn item(&self) -> T {
        // TODO: assert `numel() == 1` (message containing "item"), return that element.
        todo!()
    }
}

impl<T: Copy + Default> Tensor<T> {
    /// A tensor of the given shape filled with `T::default()` (zero for numbers).
    pub fn zeros(shape: &[usize]) -> Self {
        // TODO: `Tensor::full` with `T::default()`.
        todo!()
    }
}

/// `t[&[i, j][..]]`: panics with the index and shape if out of bounds.
impl<T> Index<&[usize]> for Tensor<T> {
    type Output = T;

    fn index(&self, index: &[usize]) -> &T {
        // TODO: use `get`; on `None` panic with a message containing "out of bounds"
        //       and the index and shape.
        todo!()
    }
}

/// `t[[i, j]]`: forwards to the slice version. Given.
impl<T, const N: usize> Index<[usize; N]> for Tensor<T> {
    type Output = T;

    fn index(&self, index: [usize; N]) -> &T {
        &self[&index[..]]
    }
}

/// Given: prints the shape and the elements in row-major order.
impl<T: Copy + fmt::Debug> fmt::Debug for Tensor<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tensor")
            .field("shape", &self.shape())
            .field("data", &self.to_vec())
            .finish()
    }
}

/// Two tensors are equal if they have the same shape and the same elements, however they are
/// laid out in memory. Given.
impl<T: Copy + PartialEq> PartialEq for Tensor<T> {
    fn eq(&self, other: &Self) -> bool {
        self.shape() == other.shape() && self.to_vec() == other.to_vec()
    }
}
