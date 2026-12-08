use crate::prelude::*;

pub fn abs<N: Number>(x: N) -> N {
    if x < N::ZERO { N::ZERO - x } else { x }
}

pub fn dot<T, V, const S: usize>(a: V, b: V) -> T
where
    T: Number,
    V: Into<Vector<T, S>>,
{
    let a = a.into();
    let b = b.into();
    a.into_iter().zip(b.into_iter()).map(|(a, b)| a * b).sum()
}

pub fn cross2d<T, V>(a: V, b: V) -> T
where
    T: Number,
    V: Into<Vector<T, 2>>,
{
    let a = a.into().nth_column_copied(1);
    let b = b.into().nth_column_copied(1);
    determinant([a, b])
}

pub fn cross3d<T, V>(a: V, b: V) -> V
where
    T: Number,
    V: Into<Vector<T, 3>> + From<[T; 3]>,
{
    let a = a.into();
    let b = b.into();
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
    .into()
}

pub fn determinant<N, M, const S: usize>(m: M) -> N
where
    N: Number,
    M: Into<SquareMatrix<N, S>>,
{
    let mut permutation: [usize; S] = core::array::from_fn(|i| i);
    let mut det = N::ZERO;
    let m = m.into().as_array();

    loop {
        let mut product = N::ONE;
        let mut inversions = 0usize;

        for i in 0..S {
            product *= m[i][permutation[i]];

            for j in (i + 1)..S {
                if permutation[i] > permutation[j] {
                    inversions += 1;
                }
            }
        }

        if inversions % 2 == 0 {
            det += product;
        } else {
            det -= product;
        }

        if !helpers::next_permutation(&mut permutation) {
            break;
        }
    }

    det
}

pub fn transpose<N, M1, M2, const R: usize, const C: usize>(mat: M1) -> M2
where
    N: Number,
    M1: Into<Matrix<N, R, C>>,
    M2: From<Matrix<N, C, R>>,
{
    let mat = mat.into();
    let mut result: Matrix<N, C, R> = Matrix::zeros();

    for i in 0..R {
        for j in 0..C {
            result[(j, i)] = mat[(i, j)]
        }
    }

    result.into()
}

pub const fn vec2<N: Number>(a: N, b: N) -> Vector<N, 2> {
    Vector::from_array([[a], [b]])
}
pub const fn vec3<N: Number>(a: N, b: N, c: N) -> Vector<N, 3> {
    Vector::from_array([[a], [b], [c]])
}
pub const fn vec4<N: Number>(a: N, b: N, c: N, d: N) -> Vector<N, 4> {
    Vector::from_array([[a], [b], [c], [d]])
}

pub fn mat2<N, V>(a: V, b: V) -> SquareMatrix<N, 2>
where
    N: Number,
    V: Into<Vector<N, 2>>,
{
    let a = a.into().nth_column_copied(1);
    let b = b.into().nth_column_copied(1);
    SquareMatrix::from_array([a, b])
}
pub fn mat3<N, V>(a: V, b: V, c: V) -> SquareMatrix<N, 3>
where
    N: Number,
    V: Into<Vector<N, 3>>,
{
    let a = a.into().nth_column_copied(1);
    let b = b.into().nth_column_copied(1);
    let c = c.into().nth_column_copied(1);
    SquareMatrix::from_array([a, b, c])
}
pub fn mat4<N, V>(a: V, b: V, c: V, d: V) -> SquareMatrix<N, 4>
where
    N: Number,
    V: Into<Vector<N, 4>>,
{
    let a = a.into().nth_column_copied(1);
    let b = b.into().nth_column_copied(1);
    let c = c.into().nth_column_copied(1);
    let d = d.into().nth_column_copied(1);
    SquareMatrix::from_array([a, b, c, d])
}

pub(crate) mod helpers {
    pub fn next_permutation<const S: usize>(permutation: &mut [usize; S]) -> bool {
        if S < 2 {
            return false;
        }

        let mut i = S - 1;

        while i > 0 && permutation[i - 1] >= permutation[i] {
            i -= 1;
        }

        if i == 0 {
            return false;
        }

        let pivot = i - 1;
        let mut j = S - 1;

        while permutation[j] <= permutation[pivot] {
            j -= 1;
        }

        permutation.swap(pivot, j);
        permutation[i..].reverse();

        true
    }
}
