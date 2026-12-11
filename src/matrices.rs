use core::ops::*;

use crate::prelude::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Matrix<T, const R: usize, const C: usize>
where
    T: Number,
{
    pub(super) inner: [[T; C]; R],
}

impl<const R: usize, const C: usize, N: Number> Matrix<N, R, C> {
    pub const ONES: Self = Matrix { inner: [[N::ONE; C]; R] };
    pub const ZEROS: Self = Matrix { inner: [[N::ZERO; C]; R] };

    pub const fn from_array(inner: [[N; C]; R]) -> Matrix<N, R, C> {
        Matrix { inner }
    }

    pub fn transpose(self) -> Matrix<N, C, R> {
        transpose(self)
    }

    pub const fn nth_row(&self, n: usize) -> [N; C] {
        self.inner[n - 1]
    }

    pub const fn nth_row_mut(&mut self, n: usize) -> &mut [N; C] {
        &mut self.inner[n - 1]
    }

    pub fn nth_column_copied(&self, n: usize) -> [N; R] {
        let mut col = [N::ZERO; R];

        for (i, row) in self.inner.iter().copied().enumerate() {
            col[i] = row[n - 1]
        }

        col
    }

    pub fn nth_column(&self, n: usize) -> impl Iterator<Item = &N> {
        self.inner.iter().map(move |row| &row[n - 1])
    }
    pub fn nth_column_mut(&mut self, n: usize) -> impl Iterator<Item = &mut N> {
        self.inner.iter_mut().map(move |row| &mut row[n - 1])
    }

    pub const fn as_flat_slice(&self) -> &[N] {
        self.inner.as_flattened()
    }
    pub const fn as_flat_mut_slice(&mut self) -> &mut [N] {
        self.inner.as_flattened_mut()
    }

    pub const fn as_array(&self) -> [[N; C]; R] {
        self.inner
    }
    pub const fn as_array_mut(&mut self) -> &mut [[N; C]; R] {
        &mut self.inner
    }

    pub fn map<F: FnMut(&mut N)>(&mut self, mut f: F) {
        for val in self {
            f(val)
        }
    }

    pub const fn as_ptr(&self) -> *const [N; C] {
        self.inner.as_ptr()
    }

    pub const fn as_mut_ptr(&mut self) -> *mut [N; C] {
        self.inner.as_mut_ptr()
    }
}

/// Square Matrix operations
impl<const S: usize, N: Number> Matrix<N, S, S> {
    /// Creates a new square matrix with the main diagonal values are equal to one and the rest is
    /// zero
    pub fn identity() -> Self {
        let mut matrix = Self::ZEROS;

        let mut i = 0;
        for rows in &mut matrix.inner {
            let mut j = 0;
            for val in rows {
                if i == j {
                    *val = N::ONE;
                }

                j += 1;
            }

            i += 1;
        }

        matrix
    }

    pub fn determinant(&self) -> N {
        determinant(self.inner)
    }

    pub fn trace(&self) -> N {
        let mut sum = N::ZERO;
        for i in 0..S {
            sum += self[(i, i)]
        }
        sum
    }

    /// Returns `None` if the matrix is singular.
    pub fn inverse(&self) -> Option<Self> {
        let mut a = self.inner;
        let mut inv = Self::identity().inner;

        for col in 0..S {
            // Partial pivoting: pick the row with the largest magnitude in this column
            let mut pivot = col;
            let mut best = abs(a[col][col]);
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
    #[rustfmt::skip]
    pub fn new_identity_scaling(scale: F) -> Self {
        Self::from_array([
            [scale,   F::ZERO, F::ZERO, F::ZERO],
            [F::ZERO, scale,   F::ZERO, F::ZERO],
            [F::ZERO, F::ZERO, scale,   F::ZERO],
            [F::ZERO, F::ZERO, F::ZERO, F::ONE],
        ])
    }
    #[rustfmt::skip]
    pub fn new_rotation_x(angle: F) -> Self {
        Self::from_array([
            [F::ONE,  F::ZERO,       F::ZERO,       F::ZERO],
            [F::ZERO, angle.cosf(),  -angle.sinf(), F::ZERO],
            [F::ZERO, angle.sinf(),  angle.cosf(),  F::ZERO],
            [F::ZERO, F::ZERO,       F::ZERO,       F::ONE],
        ])
    }
    #[rustfmt::skip]
    pub fn new_rotation_y(angle: F) -> Self {
        Self::from_array([
            [angle.cosf(),  F::ZERO, angle.sinf(), F::ZERO],
            [F::ZERO,       F::ONE,  F::ZERO,      F::ZERO],
            [-angle.sinf(), F::ZERO, angle.cosf(), F::ZERO],
            [F::ZERO,       F::ZERO, F::ZERO,      F::ONE],
        ])
    }
    #[rustfmt::skip]
    pub fn new_rotation_z(angle: F) -> Self {
        Self::from_array([
            [angle.cosf(), -angle.sinf(), F::ZERO, F::ZERO],
            [angle.sinf(), angle.cosf(),  F::ZERO, F::ZERO],
            [F::ZERO,      F::ZERO,       F::ONE,  F::ZERO],
            [F::ZERO,      F::ZERO,       F::ZERO, F::ONE],
        ])
    }

    #[rustfmt::skip]
    pub fn new_rotation(mut axis: Vector<F, 3>) -> Self {
        let angle = axis.magnitude();
        if angle == F::ZERO {
            return Matrix::identity()
        }

        axis = axis.normalized();
        let (ax, ay, az) = axis.xyz();
        let c = angle.cosf();
        let s = angle.sinf();
        let t = F::ONE - c;

        Matrix::from_array([
            [t * ax * ax + c,      t * ax * ay - s * az, t * ax * az + s * ay, F::ZERO], 
            [t * ax * ay - s * az, t * ay * ay + c,      t * ay * az - s * ax, F::ZERO],
            [t * az - s * ay,      t * ay * az + s * ax, t * ax * ax + c,      F::ZERO],
            [F::ZERO,              F::ZERO,              F::ZERO,              F::ONE],
        ])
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
        let mut index = 0;

        for i in 1..=M {
            let lhs_row = self.nth_row(i);
            for j in 1..=P {
                let rhs_column = rhs.nth_column_copied(j);

                new_matrix[index] = dot(lhs_row, rhs_column);
                index += 1;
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
    /// 0 indexed as (row, column)
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        &self.inner[index.0][index.1]
    }
}

impl<const R: usize, const C: usize, N: Number> Index<usize> for Matrix<N, R, C> {
    type Output = N;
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
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let i = index / C;
        let j = index % C;
        &mut self.inner[i][j]
    }
}

impl<const R: usize, const C: usize, N: Number> IntoIterator for Matrix<N, R, C> {
    type Item = N;
    type IntoIter = core::iter::Flatten<core::array::IntoIter<[N; C], R>>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter().flatten()
    }
}

impl<'a, const R: usize, const C: usize, N: Number> IntoIterator for &'a Matrix<N, R, C> {
    type Item = &'a N;
    type IntoIter = core::iter::Flatten<core::slice::Iter<'a, [N; C]>>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter().flatten()
    }
}

impl<'a, const R: usize, const C: usize, N: Number> IntoIterator for &'a mut Matrix<N, R, C> {
    type Item = &'a mut N;
    type IntoIter = core::iter::Flatten<core::slice::IterMut<'a, [N; C]>>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter_mut().flatten()
    }
}


impl<T, const R: usize, const C: usize> core::fmt::Display for Matrix<T, R, C>
where T: Number + core::fmt::Display
{
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                #[cfg(feature = "std")]
                fn val_width<T: Number + core::fmt::Display>(val: &T, f: &mut core::fmt::Formatter<'_>) -> usize {
                    match f.precision() {
                        Some(precision) => format!("{val:.precision$}")
                            .chars()
                            .count(),
                        None => format!("{val}").chars().count(),
                    }
                }

                #[cfg(not(feature = "std"))]
                fn val_width<T: Number+ core::fmt::Display>(_: &T, _: &mut core::fmt::Formatter<'_>) -> usize {
                    4
                }

                if R == 0 || C == 0 {
                    return write!(f, "[ ]");
                }

                let mut max_length = 0;

                for i in 0..R {
                    for j in 0..C {
                        max_length = crate::max(max_length, val_width(&self[(i, j)], f));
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
                                write!(f, "{:>precision$}", self[(i, j)])?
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
