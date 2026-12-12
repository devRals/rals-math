use crate::prelude::*;

pub fn max<N: Number>(a: N, b: N) -> N {
    if a > b { a } else { b }
}
pub fn min<N: Number>(a: N, b: N) -> N {
    if a < b { a } else { b }
}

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
    let (ax, ay) = a.into().xy();
    let (bx, by) = b.into().xy();
    ax * by - ay * bx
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
    let mut result: Matrix<N, C, R> = Matrix::ZEROS;

    for i in 0..R {
        for j in 0..C {
            result[(j, i)] = mat[(i, j)]
        }
    }

    result.into()
}

pub const fn vec2<N: Number>(a: N, b: N) -> Vector2<N> {
    Vector::from_array([[a], [b]])
}
pub const fn vec3<N: Number>(a: N, b: N, c: N) -> Vector3<N> {
    Vector::from_array([[a], [b], [c]])
}
pub const fn vec4<N: Number>(a: N, b: N, c: N, d: N) -> Vector4<N> {
    Vector::from_array([[a], [b], [c], [d]])
}

pub fn mat2<N, V>(a: V, b: V) -> Matrix2<N>
where
    N: Number,
    V: Into<Vector<N, 2>>,
{
    let a = a.into();
    let b = b.into();
    SquareMatrix::from_array([[a[0], a[1]], [b[0], b[2]]])
}
pub fn mat3<N, V>(a: V, b: V, c: V) -> Matrix3<N>
where
    N: Number,
    V: Into<Vector<N, 3>>,
{
    let a = a.into();
    let b = b.into();
    let c = c.into();
    SquareMatrix::from_array([[a[0], a[1], a[2]], [b[0], b[1], b[2]], [c[0], c[1], c[2]]])
}
pub fn mat4<N, V>(a: V, b: V, c: V, d: V) -> Matrix4<N>
where
    N: Number,
    V: Into<Vector<N, 4>>,
{
    let a = a.into();
    let b = b.into();
    let c = c.into();
    let d = d.into();
    SquareMatrix::from_array([
        [a[0], a[1], a[2], a[0]],
        [b[0], b[1], b[2], b[1]],
        [c[0], c[1], c[2], c[2]],
        [d[0], d[1], d[2], d[3]],
    ])
}
pub fn magnitude_squared<F, V, const S: usize>(v: V) -> F
where
    F: Number,
    V: Into<Vector<F, S>>,
{
    v.into().into_iter().map(|x| x * x).sum()
}

pub fn distance_squared<N, V, const S: usize>(from: V, target: V) -> N
where
    N: Number,
    V: Into<Vector<N, S>> + From<Vector<N, S>>,
{
    let mut sum = N::ZERO;

    for (x, y) in from.into().into_iter().zip(target.into()) {
        let dist = x - y;
        let squared = dist * dist;
        sum += squared;
    }

    sum
}

#[cfg(feature = "std")]
pub fn magnitude<F, V, const S: usize>(v: V) -> F
where
    F: Float,
    V: Into<Vector<F, S>>,
{
    F::sqrtf(magnitude_squared(v))
}

#[cfg(feature = "std")]
pub fn length<F, V, const S: usize>(v: V) -> F
where
    F: Float,
    V: Into<Vector<F, S>>,
{
    magnitude(v)
}

#[cfg(feature = "std")]
pub fn distance<F, V, const S: usize>(from: V, target: V) -> F
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    F::sqrtf(distance_squared(from, target))
}

/// # Safety
/// Make sure [`magnitude`] returns a none-zero value
/// otherwise the vector gets "poisened" with `NaN`
/// Try using one of these methods instead:
/// - [`try_normalized`]
/// - [`normalized_or`]
/// - [`normalized_or_self`]
/// - [`normalized_or_zero`]
#[cfg(feature = "std")]
pub fn normalize<F, V, const S: usize>(v: V) -> V
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    let v = v.into();
    (v / magnitude(v)).into()
}

#[cfg(feature = "std")]
pub fn try_normalized<F, V, const S: usize>(v: V) -> Option<V>
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    let v = v.into();
    let mag = v.magnitude();
    if mag == F::ZERO {
        None
    } else {
        Some((v / mag).into())
    }
}

#[cfg(feature = "std")]
pub fn normalized_or<F, V, const S: usize>(v: V, fallback: V) -> V
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    try_normalized(v).unwrap_or(fallback)
}

#[cfg(feature = "std")]
pub fn normalized_or_zero<F, V, const S: usize>(v: V) -> V
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    try_normalized(v).unwrap_or(Vector::ZEROS.into())
}

#[cfg(feature = "cam")]
mod cam_functions {
    use crate::prelude::*;

    #[rustfmt::skip]
    pub fn look_at_lh<F, V>(eye: V, target: V, up: V) -> Matrix4<F>
    where
        F: Float,
        V: Into<Vector3<F>>,
    {
        let (eye, target, world_up) = (eye.into(), target.into(), up.into());
        let front = (target - eye).normalized_or(Vector3::Z);
        let right = cross3d(world_up, front).normalized_or(Vector3::X);
        let up = cross3d(front, right);

        Matrix::from_array([
            [right[0], right[1], right[2], -dot(right, eye)],
            [up[0],    up[1],    up[2],    -dot(up, eye)],
            [front[0], front[1], front[2], -dot(front, eye)],
            [F::ZERO,  F::ZERO,  F::ZERO,   F::ONE],
        ])
    }

    #[rustfmt::skip]
    pub fn look_at_rh<F, V>(eye: V, target: V, up: V) -> Matrix4<F>
    where
        F: Float,
        V: Into<Vector3<F>>,
    {
        let (eye, target, world_up) = (eye.into(), target.into(), up.into());
        let back = (eye - target).normalized_or(Vector3::Z);
        let right = cross3d(world_up, back).normalized_or(Vector3::X);
        let up = cross3d(back, right);

        Matrix::from_array([
            [right[0], right[1], right[2], -dot(right, eye)],
            [up[0],    up[1],    up[2],    -dot(up, eye)],
            [back[0],  back[1],  back[2],  -dot(back, eye)],
            [F::ZERO,  F::ZERO,  F::ZERO,   F::ONE],
        ])
    }

    #[rustfmt::skip]
    pub fn perspective_lh_no<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F>
    {
        let two = F::from(2);
        let tan_half_fov = (fov / two).tanf();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                     F::ZERO                           ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                     F::ZERO                           ],
            [F::ZERO,                          F::ZERO,               (far + near) / (far - near), -(two * far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               F::ONE,                      F::ZERO                           ]
        ])
    }

    #[rustfmt::skip]
    pub fn perspective_lh_zo<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F>
    {
        let two = F::from(2);
        let tan_half_fov = (fov / two).tanf();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                     F::ZERO                     ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                     F::ZERO                     ], 
            [F::ZERO,                          F::ZERO,               far / (far - near),          -(far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               F::ONE,                      F::ZERO                     ]
        ])
    }

    #[rustfmt::skip]
    pub fn perspective_rh_no<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F> {
        let two = F::from(2);
        let tan_half_fov = (fov / two).tanf();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                      F::ZERO                           ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                      F::ZERO                           ], 
            [F::ZERO,                          F::ZERO,               -(far + near) / (far - near), -(two * far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               -F::ONE,                      F::ZERO                           ]
        ])
    }

    #[rustfmt::skip]
    pub fn perspective_rh_zo<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F> {
        let two = F::from(2);
        let tan_half_fov = (fov / two).tanf();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                      F::ZERO           ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                      F::ZERO           ], 
            [F::ZERO,                          F::ZERO,               far / (near - far), -(far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               -F::ONE,                      F::ZERO           ]
        ])
    }
}

#[cfg(feature = "cam")]
pub use cam_functions::*;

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
