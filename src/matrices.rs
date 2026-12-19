use core::ops::*;

use crate::prelude::*;

pub use crate::alises::{
    ByteMatrix, DMatrix, FMatrix, IMatrix, Matrix2, Matrix3, Matrix4, SquareMatrix, UMatrix,
};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// I suck at serde so idc
// #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Matrix<T, const R: usize, const C: usize>
where
    T: Number,
{
    pub(super) inner: [[T; C]; R],
}

impl<const R: usize, const C: usize, N: Number> Matrix<N, R, C> {
    /// A matrix with all values equal to one
    pub const ONES: Self = Matrix {
        inner: [[N::ONE; C]; R],
    };
    /// A matrix with all values equal to zero
    pub const ZEROS: Self = Matrix {
        inner: [[N::ZERO; C]; R],
    };

    /// Constructs a matrix with the given matrix data
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// // Constructs a 2x3 matrix
    /// Matrix::from_array([
    ///     [1.0f32, 2.0, 3.0],
    ///     [4.0, 5.0, 6.0]
    /// ]);
    ///
    /// # }
    /// ```
    pub const fn from_array(inner: [[N; C]; R]) -> Matrix<N, R, C> {
        Matrix { inner }
    }

    /// Transposes the matrix
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1.0, 2.0],
    ///     [3.0, 4.0]
    /// ]);
    ///
    /// assert_eq!(m.transpose(), [
    ///     [1.0, 3.0],
    ///     [2.0, 4.0]
    /// ].into());
    /// # }
    /// ```
    pub fn transpose(self) -> Matrix<N, C, R> {
        transpose(self)
    }

    /// Returns the `n`'th row of the matrix
    ///
    /// Example:
    ///
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1.0, 2.0],
    ///     [3.0, 4.0]
    /// ]);
    ///
    /// assert_eq!(m.nth_row(2), [3.0, 4.0]);
    /// # }
    /// ```
    pub const fn nth_row(&self, n: usize) -> [N; C] {
        self.inner[n - 1]
    }

    /// Returns a mutable reference to the `n`'th row of the matrix
    ///
    /// Example:
    ///
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1.0, 2.0],
    ///     [3.0, 4.0]
    /// ]);
    ///
    /// *m.nth_row_mut(2) = [5.0, 6.0];
    ///
    /// assert_eq!(m.nth_row(2), [5.0, 6.0]);
    /// # }
    /// ```
    pub const fn nth_row_mut(&mut self, n: usize) -> &mut [N; C] {
        &mut self.inner[n - 1]
    }

    /// Returns a copy of the `n`'th column of the matrix
    /// Matrices are stored in the row major order in `rals_math`
    /// So getting a columns values requires iteration over rows
    /// If you don't want copies you may want to use [`Matrix::nth_column`] or [`Matrix::nth_column_mut`] instead
    ///
    /// Example:
    ///
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1.0, 2.0],
    ///     [3.0, 4.0]
    /// ]);
    ///
    /// assert_eq!(m.nth_column_copied(2), [2.0, 4.0]);
    /// # }
    /// ```
    pub fn nth_column_copied(&self, n: usize) -> [N; R] {
        let mut col = [N::ZERO; R];

        for (i, row) in self.inner.iter().copied().enumerate() {
            col[i] = row[n - 1]
        }

        col
    }

    /// Returns an iterator over `n`'th column values
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    /// let second_column = [2, 4];
    ///
    /// for (&value, expected) in m.nth_column(2).zip(second_column) {
    ///     assert_eq!(value, expected);
    /// }
    /// # }
    /// ```
    ///
    pub fn nth_column(&self, n: usize) -> impl Iterator<Item = &N> {
        self.inner.iter().map(move |row| &row[n - 1])
    }

    /// Returns an iterator with mutable references to the `n`'th column values
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// for value in m.nth_column_mut(2) {
    ///     *value *= 2;
    /// }
    ///
    /// assert_eq!(m.nth_column_copied(2), [4, 8]);
    /// # }
    /// ```
    pub fn nth_column_mut(&mut self, n: usize) -> impl Iterator<Item = &mut N> {
        self.inner.iter_mut().map(move |row| &mut row[n - 1])
    }

    /// Returns a slice of the matrix in row-major order
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// assert_eq!(m.as_flat_slice(), &[1, 2, 3, 4]);
    /// # }
    /// ```
    pub const fn as_flat_slice(&self) -> &[N] {
        self.inner.as_flattened()
    }
    /// Returns a mutable slice of the matrix in row-major order
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// for value in m.as_flat_mut_slice() {
    ///     *value *= 4;
    /// }
    ///
    /// assert_eq!(m.as_flat_slice(), &[4, 8, 12, 16]);
    /// # }
    /// ```
    pub const fn as_flat_mut_slice(&mut self) -> &mut [N] {
        self.inner.as_flattened_mut()
    }

    /// Returns the inner array of the matrix in row-major order
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// assert_eq!(m.as_array(), [[1, 2], [3, 4]]);
    /// # }
    /// ```
    pub const fn as_array(&self) -> [[N; C]; R] {
        self.inner
    }
    /// Returns a mutable reference of the inner array of the matrix in row-major order
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// m.as_array_mut()[1][0] = 5;
    ///
    /// assert_eq!(m.as_array(), [[1, 2], [5, 4]]);
    /// # }
    /// ```
    pub const fn as_array_mut(&mut self) -> &mut [[N; C]; R] {
        &mut self.inner
    }

    /// Replaces all inner values with result of given closure
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// m.map(|value| value * 2 + 1);
    ///
    /// assert_eq!(m.as_array(), [[3, 5], [7, 9]]);
    /// # }
    /// ```
    pub fn map<F: Fn(N) -> N>(&mut self, f: F) {
        for val in self {
            *val = f(*val)
        }
    }

    /// Just like [`Self::map`] but creates a new matrix instead of mutating
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// assert_eq!(m.mapped(|value| value * 2 + 1).as_array(), [[3, 5], [7, 9]]);
    /// # }
    /// ```
    pub fn mapped<F: Fn(N) -> N>(self, f: F) -> Matrix<N, R, C> {
        let mut new_mat = self;
        for val in &mut new_mat {
            *val = f(*val)
        }
        new_mat
    }

    /// Returns a raw-pointer that points to the very first element of the matrix
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// assert_eq!(m.as_ptr(), &m.as_flat_slice()[0] as *const i32);
    /// # }
    /// ```
    pub const fn as_ptr(&self) -> *const N {
        self.inner.as_flattened().as_ptr()
    }

    /// Returns a mutable raw-pointer that points to the very first element of the matrix
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let mut m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// unsafe { *m.as_mut_ptr() = 5; };
    ///
    /// assert_eq!(m.as_array(), [[5, 2], [3, 4]]);
    /// # }
    /// ```
    pub const fn as_mut_ptr(&mut self) -> *mut N {
        self.inner.as_flattened_mut().as_mut_ptr()
    }
}

/// Square Matrix operations
impl<const S: usize, N: Number> Matrix<N, S, S> {
    /// Creates a new square matrix with the main diagonal values are equal to one and the rest is zero
    /// This constructor only available for square matrices
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m: Matrix<u8, 4, 4> = Matrix::identity();
    /// assert_eq!(m.as_array(), [
    ///     [1, 0, 0, 0],
    ///     [0, 1, 0, 0],
    ///     [0, 0, 1, 0],
    ///     [0, 0, 0, 1],
    /// ]);
    ///
    /// # }
    /// ```
    pub fn identity() -> Self {
        let mut matrix = Self::ZEROS;

        for i in 0..S {
            matrix[(i, i)] = N::ONE;
        }

        matrix
    }

    /// Calculates the determinant of this matrix.
    /// This method only available for square matrices
    ///
    /// Example:
    /// ```
    /// # use rals_math::matrices::Matrix;
    /// # fn main() {
    /// let m = Matrix::from_array([
    ///     [1, 2],
    ///     [3, 4]
    /// ]);
    ///
    /// assert_eq!(m.determinant(), -2);
    /// # }
    /// ```
    pub fn determinant(&self) -> N {
        determinant(self.inner)
    }

    /// A `R x C` matrix (R rows, C columns) of numbers, stored in row-major order.
    /// Vectors are matrices with one column. See [`Vector`].
    ///
    /// Returns the sum of the main diagonal values.
    pub fn trace(&self) -> N {
        let mut sum = N::ZERO;
        for i in 0..S {
            sum += self[(i, i)]
        }
        sum
    }

    /// Computes the inverse using Gauss-Jordan elimination with partial pivoting.
    /// Returns `None` if the matrix is singular (not invertible).
    /// Note: with integer types, the divisions truncate, so only use this with float types.
    pub fn inverse(&self) -> Option<Self> {
        let mut a = self.inner;
        let mut inv = Self::identity().inner;

        for col in 0..S {
            // Partial pivoting: pick the row with the largest magnitude in this column
            let mut pivot = col;
            let mut best = abs(a[col][col]);

            #[allow(clippy::needless_range_loop)]
            for row in (col + 1)..S {
                let v = abs(a[row][col]);
                if v > best {
                    best = v;
                    pivot = row;
                }
            }

            if best == N::ZERO {
                return None; // singular
            }

            a.swap(col, pivot);
            inv.swap(col, pivot);

            // Normalize the pivot row
            let p = a[col][col];
            for j in 0..S {
                a[col][j] /= p;
                inv[col][j] /= p;
            }

            // Eliminate this column from every other row
            for row in 0..S {
                if row == col {
                    continue;
                }
                let factor = a[row][col];
                if factor == N::ZERO {
                    continue;
                }
                for j in 0..S {
                    let x = a[col][j] * factor;
                    a[row][j] -= x;
                    let y = inv[col][j] * factor;
                    inv[row][j] -= y;
                }
            }
        }

        Some(Self { inner: inv })
    }
}

#[cfg(feature = "transform")]
impl<F: Float> SquareMatrix<F, 4> {
    /// Builds a 4x4 translation matrix that moves points by `translation`.
    #[rustfmt::skip]
    pub fn new_translation(translation: Vector<F, 3>) -> Self {
        let [tx, ty, tz] = translation.into();

        Self::from_array([
            [F::ONE,  F::ZERO, F::ZERO, tx],
            [F::ZERO, F::ONE,  F::ZERO, ty],
            [F::ZERO, F::ZERO, F::ONE,  tz],
            [F::ZERO, F::ZERO, F::ZERO, F::ONE],
        ])
    }

    /// Builds a 4x4 matrix that scales each axis by the matching component of `scale`.
    #[rustfmt::skip]
    pub fn new_scaling(scale: Vector<F, 3>) -> Self {
        let [sx, sy, sz] = scale.into();

        Self::from_array([
            [sx,      F::ZERO, F::ZERO, F::ZERO],
            [F::ZERO, sy,      F::ZERO, F::ZERO],
            [F::ZERO, F::ZERO, sz,      F::ZERO],
            [F::ZERO, F::ZERO, F::ZERO, F::ONE],
        ])
    }

    /// Builds a 4x4 matrix that scales all three axes by the same `scale` factor.
    #[rustfmt::skip]
    pub fn new_identity_scaling(scale: F) -> Self {
        Self::from_array([
            [scale,   F::ZERO, F::ZERO, F::ZERO],
            [F::ZERO, scale,   F::ZERO, F::ZERO],
            [F::ZERO, F::ZERO, scale,   F::ZERO],
            [F::ZERO, F::ZERO, F::ZERO, F::ONE],
        ])
    }

    /// Builds a 4x4 rotation matrix around the X axis. `angle` is in radians.
    #[rustfmt::skip]
    pub fn new_rotation_x(angle: F) -> Self {
        Self::from_array([
            [F::ONE,  F::ZERO,       F::ZERO,       F::ZERO],
            [F::ZERO, angle.cos(),  -angle.sin(), F::ZERO],
            [F::ZERO, angle.sin(),  angle.cos(),  F::ZERO],
            [F::ZERO, F::ZERO,       F::ZERO,       F::ONE],
        ])
    }

    /// Builds a 4x4 rotation matrix around the Y axis. `angle` is in radians.
    #[rustfmt::skip]
    pub fn new_rotation_y(angle: F) -> Self {
        Self::from_array([
            [angle.cos(),  F::ZERO, angle.sin(), F::ZERO],
            [F::ZERO,       F::ONE,  F::ZERO,      F::ZERO],
            [-angle.sin(), F::ZERO, angle.cos(), F::ZERO],
            [F::ZERO,       F::ZERO, F::ZERO,      F::ONE],
        ])
    }

    /// Builds a 4x4 rotation matrix around the Z axis. `angle` is in radians.
    #[rustfmt::skip]
    pub fn new_rotation_z(angle: F) -> Self {
        Self::from_array([
            [angle.cos(), -angle.sin(), F::ZERO, F::ZERO],
            [angle.sin(), angle.cos(),  F::ZERO, F::ZERO],
            [F::ZERO,      F::ZERO,       F::ONE,  F::ZERO],
            [F::ZERO,      F::ZERO,       F::ZERO, F::ONE],
        ])
    }

    /// Builds a 4x4 rotation matrix from an axis-angle vector (rotation vector).
    /// The direction of `axis` is the rotation axis and its length is the angle in radians.
    /// A zero vector returns the identity matrix.
    #[rustfmt::skip]
    pub fn new_rotation(mut axis: Vector<F, 3>) -> Self {
        let angle = axis.magnitude();
        if angle == F::ZERO {
            return Matrix::identity()
        }

        axis = axis.normalized();
        let (ax, ay, az) = axis.xyz();
        let c = angle.cos();
        let s = angle.sin();
        let t = F::ONE - c;

        Matrix::from_array([
            [t*ax*ax + c,     t*ax*ay - s*az,  t*ax*az + s*ay, F::ZERO],
            [t*ax*ay + s*az,  t*ay*ay + c,     t*ay*az - s*ax, F::ZERO],
            [t*ax*az - s*ay,  t*ay*az + s*ax,  t*az*az + c,    F::ZERO],
            [F::ZERO,         F::ZERO,         F::ZERO,        F::ONE],
        ])
    }
}

impl<N: Number, const R: usize, const C: usize> Default for Matrix<N, R, C> {
    fn default() -> Self {
        Matrix::ZEROS
    }
}

impl<N: Number, const R: usize, const C: usize> From<[[N; C]; R]> for Matrix<N, R, C> {
    fn from(value: [[N; C]; R]) -> Self {
        Matrix { inner: value }
    }
}

impl<N: Number, const R: usize, const C: usize> From<Matrix<N, R, C>> for [[N; C]; R] {
    fn from(value: Matrix<N, R, C>) -> Self {
        value.inner
    }
}

impl<const R: usize, const C: usize, N: Number> Add for Matrix<N, R, C> {
    type Output = Matrix<N, R, C>;
    fn add(self, rhs: Self) -> Self::Output {
        let mut new_matrix = Matrix::ZEROS;
        for (i, (a, b)) in self.into_iter().zip(rhs).enumerate() {
            new_matrix[i] = a + b;
        }

        new_matrix
    }
}
impl<const R: usize, const C: usize, N: Number> AddAssign for Matrix<N, R, C> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs
    }
}

impl<const R: usize, const C: usize, N: Number> Sub for Matrix<N, R, C> {
    type Output = Matrix<N, R, C>;
    fn sub(self, rhs: Self) -> Self::Output {
        let mut new_matrix = Matrix::ZEROS;
        for (i, (a, b)) in self.into_iter().zip(rhs).enumerate() {
            new_matrix[i] = a - b;
        }

        new_matrix
    }
}
impl<const R: usize, const C: usize, N: Number> SubAssign for Matrix<N, R, C> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs
    }
}

impl<const R: usize, const C: usize, N: Number> Mul<N> for Matrix<N, R, C> {
    type Output = Matrix<N, R, C>;
    fn mul(self, rhs: N) -> Self::Output {
        let mut new_matrix = self;
        for x in &mut new_matrix {
            *x *= rhs;
        }

        new_matrix
    }
}

impl<const R: usize, const C: usize, N: Number> MulAssign<N> for Matrix<N, R, C> {
    fn mul_assign(&mut self, rhs: N) {
        *self = *self * rhs
    }
}

impl<const M: usize, const N: usize, const P: usize, T> Mul<Matrix<T, N, P>> for Matrix<T, M, N>
where
    T: Number,
{
    type Output = Matrix<T, M, P>;
    fn mul(self, rhs: Matrix<T, N, P>) -> Self::Output {
        let mut new_matrix = Matrix::ZEROS;

        for i in 1..=M {
            let lhs_row = self.nth_row(i);
            for j in 1..=P {
                let rhs_column = rhs.nth_column_copied(j);
                let index = (i - 1) * P + (j - 1);

                new_matrix[index] = dot(lhs_row, rhs_column);
            }
        }

        new_matrix
    }
}

impl<const R: usize, const C: usize, N: Number> Div<N> for Matrix<N, R, C> {
    type Output = Matrix<N, R, C>;
    fn div(self, rhs: N) -> Self::Output {
        let mut new_matrix = self;
        for x in &mut new_matrix {
            *x /= rhs;
        }

        new_matrix
    }
}
impl<const R: usize, const C: usize, N: Number> DivAssign<N> for Matrix<N, R, C> {
    fn div_assign(&mut self, rhs: N) {
        *self = *self / rhs
    }
}

impl<const R: usize, const C: usize, N: SignedNumber> Neg for Matrix<N, R, C> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        let mut result = self;
        for x in &mut result {
            *x = -*x;
        }
        result
    }
}

impl<const R: usize, const C: usize, N: Number> Index<(usize, usize)> for Matrix<N, R, C> {
    type Output = N;
    /// Element at (Row, Column), 0-indexed
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        &self.inner[index.0][index.1]
    }
}

impl<const R: usize, const C: usize, N: Number> Index<usize> for Matrix<N, R, C> {
    type Output = N;
    /// Element at a flat row-major index, 0-indexed.
    fn index(&self, index: usize) -> &Self::Output {
        let i = index / C;
        let j = index % C;
        &self.inner[i][j]
    }
}

impl<const R: usize, const C: usize, N: Number> IndexMut<(usize, usize)> for Matrix<N, R, C> {
    /// 0 indexed as (row, column)
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        &mut self.inner[index.0][index.1]
    }
}

impl<const R: usize, const C: usize, N: Number> IndexMut<usize> for Matrix<N, R, C> {
    /// Element at (Row, Column), 0-indexed
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let i = index / C;
        let j = index % C;
        &mut self.inner[i][j]
    }
}

impl<const R: usize, const C: usize, N: Number> IntoIterator for Matrix<N, R, C> {
    type Item = N;
    type IntoIter = core::iter::Flatten<core::array::IntoIter<[N; C], R>>;
    /// Iterates over all elements in row-major order
    /// (by value, by reference and by mutable reference).
    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter().flatten()
    }
}

impl<'a, const R: usize, const C: usize, N: Number> IntoIterator for &'a Matrix<N, R, C> {
    type Item = &'a N;
    type IntoIter = core::iter::Flatten<core::slice::Iter<'a, [N; C]>>;
    /// Iterates over all elements in row-major order
    /// (by value, by reference and by mutable reference).
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter().flatten()
    }
}

impl<'a, const R: usize, const C: usize, N: Number> IntoIterator for &'a mut Matrix<N, R, C> {
    type Item = &'a mut N;
    type IntoIter = core::iter::Flatten<core::slice::IterMut<'a, [N; C]>>;
    /// Iterates over all elements in row-major order
    /// (by value, by reference and by mutable reference).
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter_mut().flatten()
    }
}

impl<T, const R: usize, const C: usize> core::fmt::Display for Matrix<T, R, C>
where
    T: Number + core::fmt::Display,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        #[cfg(feature = "std")]
        fn val_width<T: Number + core::fmt::Display>(
            val: &T,
            f: &mut core::fmt::Formatter<'_>,
        ) -> usize {
            match f.precision() {
                Some(precision) => format!("{val:.precision$}").chars().count(),
                None => format!("{val}").chars().count(),
            }
        }

        #[cfg(not(feature = "std"))]
        fn val_width<T: Number + core::fmt::Display>(
            _: &T,
            _: &mut core::fmt::Formatter<'_>,
        ) -> usize {
            4
        }

        if R == 0 || C == 0 {
            return write!(f, "[ ]");
        }

        let mut max_length = 0;

        for i in 0..R {
            for j in 0..C {
                max_length = max(max_length, val_width(&self[(i, j)], f));
            }
        }

        let max_length_with_space = max_length + 1;

        writeln!(f)?;
        writeln!(
            f,
            "  ┌ {:>width$} ┐",
            "",
            width = max_length_with_space * C - 1
        )?;

        for i in 0..R {
            write!(f, "  │")?;
            for j in 0..C {
                let number_length = val_width(&self[(i, j)], f) + 1;
                let pad = max_length_with_space - number_length;
                write!(f, " {:>thepad$}", "", thepad = pad)?;
                match f.precision() {
                    Some(precision) => {
                        write!(f, "{:>w$.p$}", self[(i, j)], w = max_length, p = precision)?
                    }
                    None => write!(f, "{}", self[(i, j)])?,
                }
            }
            writeln!(f, " │")?;
        }

        writeln!(
            f,
            "  └ {:>width$} ┘",
            "",
            width = max_length_with_space * C - 1
        )?;
        writeln!(f)
    }
}

// SAFETY: Matrix is `#[repr(C)]` and holds only `[[T; C]; R]`.
// An all-zero bit pattern is valid whenever it is valid for `T`.
#[cfg(feature = "bytemuck")]
unsafe impl<N, const R: usize, const C: usize> bytemuck::Pod for Matrix<N, R, C> where
    N: Number + bytemuck::Pod
{
}
// SAFETY: `#[repr(C)]` struct with a single field, so there is no padding.
// Nested arrays of `T` have no padding either, and `T: Pod` guarantees
// that every bit pattern is valid and that `T` is `Copy + 'static`.
#[cfg(feature = "bytemuck")]
unsafe impl<N, const R: usize, const C: usize> bytemuck::Zeroable for Matrix<N, R, C> where
    N: Number + bytemuck::Zeroable
{
}
