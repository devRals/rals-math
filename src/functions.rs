use crate::prelude::*;

/// Returns the absolute value of `x`
/// This functions supports unsigned integers so use it as you know how it behaves
///
/// Example:
/// ```
/// # use rals_math::functions::abs;
/// # fn main() {
/// assert_eq!(abs(3), 3);
/// assert_eq!(abs(-5), 5);
/// # }
/// ```
pub fn abs<N: Number>(x: N) -> N {
    if x < N::ZERO { N::ZERO - x } else { x }
}

/// Returns the remainder of `a` / `divisor`
pub fn modulus<N: Number>(a: N, divisor: N) -> N {
    a % divisor
}

/// Returns the linear interpolation of values between `a` and `b` respect  to `t`
///
/// Example:
/// ```
/// # use rals_math::functions::mix;
/// # fn main() {
/// assert_eq!(mix(4.0, 10.0, 0.5), 7.0);
/// # }
/// ```
pub fn mix<N: Number, M>(a: M, b: M, t: N) -> M
where
    M: Add<Output = M> + Mul<N, Output = M>,
{
    a * (N::ONE - t) + b * t
}

/// Returns the biggest value
///
/// Example:
/// ```
/// # use rals_math::functions::max;
/// # fn main() {
/// assert_eq!(max(2, 5), 5);
/// # }
/// ```
pub fn max<N: Number>(a: N, b: N) -> N {
    if a > b { a } else { b }
}
/// Returns the smallest value
///
/// Example:
/// ```
/// # use rals_math::functions::min;
/// # fn main() {
/// assert_eq!(min(2, 5), 2);
/// # }
/// ```
pub fn min<N: Number>(a: N, b: N) -> N {
    if a < b { a } else { b }
}

/// Returns the value `a` if it's between `max` and `min`
/// Returns nearest `max` or `min` respect `a` otherwise
///
/// Example:
/// ```
/// # use rals_math::functions::clamp;
/// # fn main() {
/// assert_eq!(clamp(3, 2, 5), 3);
/// assert_eq!(clamp(8, 2, 5), 5);
/// assert_eq!(clamp(1, 2, 5), 2);
/// # }
/// ```
pub fn clamp<N: Number>(a: N, min: N, max: N) -> N {
    if a > max {
        max
    } else if a < min {
        min
    } else {
        a
    }
}

/// Returns one of `-1` `1` or `0` respect to sign of given `a` value
///
/// Example:
/// ```
/// # use rals_math::functions::sign;
/// # fn main() {
/// assert_eq!(sign(-30), -1);
/// assert_eq!(sign(0.0), 0.0);
/// assert_eq!(sign(0), 0);
/// assert_eq!(sign(2), 1);
/// # }
/// ```
pub fn sign<N: SignedNumber>(a: N) -> N {
    if a == N::ZERO {
        N::ZERO
    } else if a < N::ZERO {
        -N::ONE
    } else {
        N::ONE
    }
}

/// Returns `a` if it's between `0` or `1`
/// Returns one of nearest `1` or `0` values respect to `a` otherwise
///
/// Example:
/// ```
/// # use rals_math::functions::saturate;
/// # fn main() {
/// assert_eq!(saturate(-30), 0);
/// assert_eq!(saturate(0.0), 0.0);
/// assert_eq!(saturate(0.5), 0.5);
/// assert_eq!(saturate(2), 1);
/// # }
/// ```
pub fn saturate<N: Number>(a: N) -> N {
    clamp(a, N::ZERO, N::ONE)
}

/// Returns the dot product of two `S` sized vectors
///
/// Example:
/// ```
/// # use rals_math::functions::dot;
/// # fn main() {
/// assert_eq!(dot([1, -2, 5], [4, 2, -3]), 4*1 + (-2)*2 + 5*(-3));
/// # }
/// ```
pub fn dot<T, V, const S: usize>(a: V, b: V) -> T
where
    T: Number,
    V: Into<Vector<T, S>>,
{
    let a = a.into();
    let b = b.into();
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Returns the cross product of two 2 sized vectors
///
/// Example:
/// ```
/// # use rals_math::functions::cross2d;
/// # fn main() {
/// assert_eq!(cross2d([3, -2], [4, 1]), (3*1) - (-8) );
/// # }
/// ```
pub fn cross2d<T, V>(a: V, b: V) -> T
where
    T: Number,
    V: Into<Vector<T, 2>>,
{
    let (ax, ay) = a.into().xy();
    let (bx, by) = b.into().xy();
    ax * by - ay * bx
}

/// Returns a new vector calculated using cross product of two 3 sized vectors
///
/// Example:
/// ```
/// # use rals_math::functions::cross3d;
/// # fn main() {
/// assert_eq!(cross3d(
///     [1, 2, 3],
///     [4, 5, 6]
/// ),  [2*6 - 3*5, 3*4 - 1*6, 1*5 - 2*4]);
/// # }
/// ```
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

/// Rounds down the given value
///
/// Example:
/// ```
/// # use rals_math::functions::floor;
/// # fn main() {
/// assert_eq!(floor(3.6), 3.0);
/// # }
/// ```
#[cfg(any(feature = "std", feature = "libm"))]
pub fn floor<F: Float>(a: F) -> F {
    a.floor()
}

/// Rounds up the given value
///
/// Example:
/// ```
/// # use rals_math::functions::ceil;
/// # fn main() {
/// assert_eq!(ceil(3.3), 4.0);
/// # }
/// ```
#[cfg(any(feature = "std", feature = "libm"))]
pub fn ceil<F: Float>(a: F) -> F {
    a.ceil()
}

/// Rounds to the nearest interger
///
/// Example:
/// ```
/// # use rals_math::functions::round;
/// # fn main() {
/// assert_eq!(round(3.3), 3.0);
/// assert_eq!(round(3.5), 4.0);
/// assert_eq!(round(-2.4), -2.0);
/// assert_eq!(round(-2.5), -3.0);
/// assert_eq!(round(3.8), 4.0);
/// # }
/// ```
#[cfg(any(feature = "std", feature = "libm"))]
pub fn round<F: Float>(a: F) -> F {
    a.round()
}

/// Returns `0` if `a` is below `edge`, otherwise `1`.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn step<F: Float>(edge: F, a: F) -> F {
    if a < edge { F::ZERO } else { F::ONE }
}

/// Smooth Hermite interpolation. Returns `0` when `a <= edge1`, `1` when `a >= edge2`,
/// and a smooth S-curve between them.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn smoothstep<F: Float>(edge1: F, edge2: F, a: F) -> F {
    let x = saturate((a - edge1) / (edge2 - edge1));
    let three = F::from(3).unwrap();
    let two = F::from(2).unwrap();
    x * x * (three - two * x)
}

/// Converts radians to degrees.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn degrees<F: Float>(a: F) -> F {
    let full_degree = F::from(180).unwrap();
    a * full_degree / F::PI()
}

/// Converts degrees to radians.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn radians<F: Float>(a: F) -> F {
    let full_degree = F::from(180).unwrap();
    a * F::PI() / full_degree
}

/// Calculates the determinant of the given matrix.
/// This method only available for square matrices
///
/// Example:
/// ```
/// # use rals_math::{functions::determinant, matrices::Matrix};
/// # fn main() {
/// let m = Matrix::from_array([
///     [1, 2],
///     [3, 4]
/// ]);
///
/// assert_eq!(determinant(m), -2);
/// # }
/// ```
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

        if inversions.is_multiple_of(2) {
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

// Returns the transpose of a matrix (rows become columns).
/// Free-function version of [`Matrix::transpose`].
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

/// Creates a [`Vector2`] from its components.
pub const fn vec2<N: Number>(a: N, b: N) -> Vector2<N> {
    Vector::from_array([[a], [b]])
}
/// Creates a  [`Vector3`] from its components.
pub const fn vec3<N: Number>(a: N, b: N, c: N) -> Vector3<N> {
    Vector::from_array([[a], [b], [c]])
}
/// Creates a  [`Vector4`] from its components.
pub const fn vec4<N: Number>(a: N, b: N, c: N, d: N) -> Vector4<N> {
    Vector::from_array([[a], [b], [c], [d]])
}

/// Creates a 2x2 matrix where each argument is one row.
pub fn mat2<N, V>(a: V, b: V) -> Matrix2<N>
where
    N: Number,
    V: Into<Vector<N, 2>>,
{
    let a = a.into();
    let b = b.into();
    SquareMatrix::from_array([[a[0], a[1]], [b[0], b[1]]])
}
/// Creates a 3x3 matrix where each argument is one row.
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
/// Creates a 4x4 matrix where each argument is one row.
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
        [a[0], a[1], a[2], a[3]],
        [b[0], b[1], b[2], b[3]],
        [c[0], c[1], c[2], c[3]],
        [d[0], d[1], d[2], d[3]],
    ])
}
/// Returns the squared length of the vector. Cheaper than [`magnitude`]
/// because it skips the square root, so prefer it for comparisons.
pub fn magnitude_squared<F, V, const S: usize>(v: V) -> F
where
    F: Number,
    V: Into<Vector<F, S>>,
{
    v.into().into_iter().map(|x| x * x).sum()
}

/// Returns the squared distance between `self` and `target`.
/// Cheaper than [`distance`], good for "which is closer" checks.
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

/// Returns the length (Euclidean norm) of the vector.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn magnitude<F, V, const S: usize>(v: V) -> F
where
    F: Float,
    V: Into<Vector<F, S>>,
{
    F::sqrt(magnitude_squared(v))
}

/// Returns the distance between `from` and `target`.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn distance<F, V, const S: usize>(from: V, target: V) -> F
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    F::sqrt(distance_squared(from, target))
}

/// Returns the vector scaled to a length of `1`, keeping its direction.
///
/// A zero-length vector produces `NaN` components, so use one of the
/// fallback versions below when the input might be zero.
///
/// # Safety
/// Make sure [`magnitude`] returns a none-zero value
/// otherwise the vector gets "poisened" with `NaN`
/// Try using one of these methods instead:
/// - [`try_normalized`]
/// - [`normalized_or`]
/// - [`normalized_or_zero`]
#[cfg(any(feature = "std", feature = "libm"))]
pub fn normalized<F, V, const S: usize>(v: V) -> V
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    let v = v.into();
    (v / magnitude(v)).into()
}

/// Like [`normalized`], but returns `None` for a zero-length vector.
#[cfg(any(feature = "std", feature = "libm"))]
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

/// Like [`normalized`], but returns `fallback` for a zero-length vector.
#[cfg(any(feature = "std", feature = "libm"))]
pub fn normalized_or<F, V, const S: usize>(v: V, fallback: V) -> V
where
    F: Float,
    V: Into<Vector<F, S>> + From<Vector<F, S>>,
{
    try_normalized(v).unwrap_or(fallback)
}

/// Like [`normalize`], but returns the zero vector for a zero-length vector.
#[cfg(any(feature = "std", feature = "libm"))]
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

    /// Builds a left-handed view matrix looking from `eye` towards `target`.
    /// `up` is the world up direction (usually `Vector3::Y`).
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

    /// Same as [`look_at_lh`], for a right-handed coordinate system.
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

    /// Builds a perspective projection matrix. `fov` is the vertical field of view
    /// in radians, `aspect` is width / height.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn perspective_lh_no<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F>
    {
        let two = F::from(2).unwrap();
        let tan_half_fov = (fov / two).tan();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                     F::ZERO                           ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                     F::ZERO                           ],
            [F::ZERO,                          F::ZERO,               (far + near) / (far - near), -(two * far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               F::ONE,                      F::ZERO                           ]
        ])
    }

    /// Builds a perspective projection matrix. `fov` is the vertical field of view
    /// in radians, `aspect` is width / height.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn perspective_lh_zo<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F>
    {
        let two = F::from(2).unwrap();
        let tan_half_fov = (fov / two).tan();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                     F::ZERO                     ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                     F::ZERO                     ], 
            [F::ZERO,                          F::ZERO,               far / (far - near),          -(far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               F::ONE,                      F::ZERO                     ]
        ])
    }

    /// Builds a perspective projection matrix. `fov` is the vertical field of view
    /// in radians, `aspect` is width / height.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn perspective_rh_no<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F> {
        let two = F::from(2).unwrap();
        let tan_half_fov = (fov / two).tan();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,                      F::ZERO                           ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,                      F::ZERO                           ], 
            [F::ZERO,                          F::ZERO,               -(far + near) / (far - near), -(two * far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               -F::ONE,                      F::ZERO                           ]
        ])
    }

    /// Builds a perspective projection matrix. `fov` is the vertical field of view
    /// in radians, `aspect` is width / height.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn perspective_rh_zo<F: Float>(aspect: F, fov: F, near: F, far: F) -> Matrix4<F> {
        let two = F::from(2).unwrap();
        let tan_half_fov = (fov / two).tan();

        Matrix4::from_array([
            [F::ONE / (aspect * tan_half_fov), F::ZERO,               F::ZERO,            F::ZERO                     ],
            [F::ZERO,                          F::ONE / tan_half_fov, F::ZERO,            F::ZERO                     ], 
            [F::ZERO,                          F::ZERO,               far / (near - far), -(far * near) / (far - near)],
            [F::ZERO,                          F::ZERO,               -F::ONE,            F::ZERO                     ]
        ])
    }

    /// Builds a orthographic projection matrix with the given frustum values.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn ortho_lh_no<F: Float>(left: F, right: F, bottom: F, top: F, near: F, far: F) -> Matrix4<F,> {
        let two = F::from(2.0).unwrap();

        Matrix4::from_array([
            [two / (right - left), F::ZERO,              F::ZERO,            -(right + left) / (right - left)],
            [F::ZERO,              two / (top - bottom), F::ZERO,            -(top + bottom) / (top - bottom)],
            [F::ZERO,              F::ZERO,              two / (far - near), -(far + near) / (far - near)    ],
            [F::ZERO,              F::ZERO,              F::ZERO,            F::ONE]
        ])
    }

    /// Builds a orthographic projection matrix with the given frustum values.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn ortho_lh_zo<F: Float>(left: F, right: F, bottom: F, top: F, near: F, far: F) -> Matrix4<F,> {
        let two = F::from(2.0).unwrap();

        Matrix4::from_array([
            [two / (right - left), F::ZERO,              F::ZERO,               -(right + left) / (right - left)],
            [F::ZERO,              two / (top - bottom), F::ZERO,               -(top + bottom) / (top - bottom)],
            [F::ZERO,              F::ZERO,              F::ONE / (far - near), -near / (far - near)            ],
            [F::ZERO,              F::ZERO,              F::ZERO,               F::ONE]
        ])
    }

    /// Builds a orthographic projection matrix with the given frustum values.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn ortho_rh_no<F: Float>(left: F, right: F, bottom: F, top: F, near: F, far: F) -> Matrix4<F,> {
        let two = F::from(2.0).unwrap();

        Matrix4::from_array([
            [two / (right - left), F::ZERO,              F::ZERO,             -(right + left) / (right - left)],
            [F::ZERO,              two / (top - bottom), F::ZERO,             -(top + bottom) / (top - bottom)],
            [F::ZERO,              F::ZERO,              -two / (far - near), -(far + near) / (far - near)    ],
            [F::ZERO,              F::ZERO,              F::ZERO,             F::ONE]
        ])
    }

    /// Builds a orthographic projection matrix with the given frustum values.
    ///
    /// The name suffix tells you the convention:
    /// - `lh` / `rh`: left-handed or right-handed coordinate system
    /// - `no`: depth range maps to [-1, 1] (OpenGL style)
    /// - `zo`: depth range maps to [0, 1] (Vulkan / Direct3D / wgpu style)
    #[rustfmt::skip]
    pub fn ortho_rh_zo<F: Float>(left: F, right: F, bottom: F, top: F, near: F, far: F) -> Matrix4<F,> {
        let two = F::from(2.0).unwrap();

        Matrix4::from_array([
            [two / (right - left), F::ZERO,              F::ZERO,                -(right + left) / (right - left)],
            [F::ZERO,              two / (top - bottom), F::ZERO,                -(top + bottom) / (top - bottom)],
            [F::ZERO,              F::ZERO,              -F::ONE / (far - near), -near / (far - near)            ],
            [F::ZERO,              F::ZERO,              F::ZERO,                F::ONE]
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
