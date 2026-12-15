use core::ops::*;

use crate::prelude::*;

/// A column vector with `S` components, stored as an `S x 1` [`Matrix`].
/// Aliases such as `Vector2`, `Vector3` and `Vector4` cover the common sizes.

/// Methods available for vectors of any size and any numeric type.
/// (Replace the existing "Row vector methods" comment, since these are column vectors.)
pub type Vector<T, const S: usize> = Matrix<T, S, 1>;

/// Row vector methods
impl<const S: usize, N: Number> Vector<N, S> {
    /// Creates a vector with every component set to `val`.
    pub const fn initial(val: N) -> Self {
        Vector::from_array([[val]; S])
    }

    /// Returns the dot product of `self` and `rhs`.
    pub fn dot(self, rhs: Self) -> N {
        dot(self, rhs)
    }

    /// Returns the squared length of the vector. Cheaper than [`Vector::magnitude`]
    /// because it skips the square root, so prefer it for comparisons.
    pub fn magnitude_squared(self) -> N {
        magnitude_squared(self)
    }

    /// Alias of [`Vector::magnitude_squared`].
    pub fn length_squared(self) -> N {
        magnitude_squared(self)
    }

    /// Returns the squared distance between `self` and `target`.
    /// Cheaper than [`Vector::distance`], good for "which is closer" checks.
    pub fn distance_squared(self, target: Self) -> N {
        distance_squared(self, target)
    }
}

#[cfg(any(feature = "std", feature = "libm"))]
impl<const S: usize, F: Float> Vector<F, S> {
    /// Returns the length (Euclidean norm) of the vector.
    pub fn magnitude(self) -> F {
        magnitude(self)
    }

    /// Alias of [`Vector::magnitude`].
    pub fn length(self) -> F {
        magnitude(self)
    }

    /// Returns the vector scaled to a length of `1`, keeping its direction.
    ///
    /// A zero-length vector produces `NaN` components, so use one of the
    /// fallback versions below when the input might be zero.
    /// # Safety
    /// Make sure [`Vector::magnitude`] returns a none-zero value
    /// otherwise the vector gets "poisened" with `NaN`
    /// Try using one of these methods instead:
    /// - [`Self::try_normalized`]
    /// - [`Self::normalized_or`]
    /// - [`Self::normalized_or_self`]
    /// - [`Self::normalized_or_zero`]
    pub fn normalized(self) -> Self {
        normalized(self)
    }

    /// Like [`Vector::normalized`], but returns `None` for a zero-length vector.
    pub fn try_normalized(self) -> Option<Self> {
        try_normalized(self)
    }

    /// Like [`Vector::normalized`], but returns `fallback` for a zero-length vector.
    pub fn normalized_or(self, fallback: Self) -> Self {
        normalized_or(self, fallback)
    }

    /// Like [`Vector::normalized`], but returns the zero vector for a zero-length vector.
    pub fn normalized_or_zero(self) -> Self {
        normalized_or_zero(self)
    }

    /// Like [`Vector::normalized`], but returns `self` unchanged for a zero-length vector.
    pub fn normalized_or_self(self) -> Self {
        normalized_or(self, self)
    }

    /// Returns the distance between `self` and `target`.
    pub fn distance(self, target: Self) -> F {
        distance(self, target)
    }
}

vector_impl!(
    {
        Dimension: 2,
        Consts: {
            /// Unit X Vector <1, 0>
            X = Vector2::from_array([[N::ONE], [N::ZERO]]);
            /// Unit Y Vector <0, 1>
            Y = Vector2::from_array([[N::ZERO], [N::ONE]]);
        }
        Methods: {
            /// Returns a vector with one more component appended.
            extend(&self, z: N) -> Vector3<N> {
                Vector3::from_array([[self[0]], [self[1]], [z]])
            }

            /// Returns a vector with the last component dropped
            cross(&self, rhs: Self) -> N {
                cross2d(*self, rhs)
            }

            /// Returns the components as a tuple.
            xy(&self) -> (N, N) {
                (self[0], self[1])
            }
        }
        ConstMethods: {
            /// Builds a vector from its components
            const new(x: N, y: N) -> Self {
                Vector::from_array([[x], [y]])
            }
        }
    }
    {
        Dimension: 3,
        Consts: {
            /// Unit X Vector <1, 0, 0>
            X = Vector3::from_array([[N::ONE], [N::ZERO], [N::ZERO]]);
            /// Unit Y Vector <0, 1, 0>
            Y = Vector3::from_array([[N::ZERO], [N::ONE], [N::ZERO]]);
            /// Unit Z Vector <0, 0, 1>
            Z = Vector3::from_array([[N::ZERO], [N::ZERO], [N::ONE]]);
        }
        Methods: {
            /// Returns a vector with one more component appended.
            extend(&self, w: N) -> Vector4<N> {
                Vector4::from_array([[self[0]], [self[1]], [self[2]], [w]])
            }

            cross(self, rhs: Self) -> Vector3<N> {
                cross3d(self, rhs)
            }

            /// Returns a vector with the last component dropped
            truncate(&self) -> Vector2<N> {
                Vector2::from_array([[self[0]],[self[1]]])
            }

            /// Returns the components as a tuple.
            xyz(&self) -> (N, N, N) {
                (self[0], self[1], self[2])
            }
        }
        ConstMethods: {
            /// Builds a vector from its components
            const new(x: N, y: N, z: N) -> Self {
                Vector::from_array([[x], [y], [z]])
            }
        }

    }
    {
        Dimension: 4,
        Consts: {
            X = Vector4::from_array([[N::ONE], [N::ZERO], [N::ZERO], [N::ZERO]]);
            Y = Vector4::from_array([[N::ZERO], [N::ONE], [N::ZERO], [N::ZERO]]);
            Z = Vector4::from_array([[N::ZERO], [N::ZERO], [N::ONE], [N::ZERO]]);
            W = Vector4::from_array([[N::ZERO], [N::ZERO], [N::ZERO], [N::ONE]]);
        }
        Methods: {
            /// Returns a vector with the last component dropped
            truncate(&self) -> Vector3<N> {
                Vector3::from_array([[self[0]], [self[1]], [self[2]]])
            }


            /// Returns the components as a tuple.
            xyzw(&self) -> (N, N, N, N) {
                (self[0], self[1], self[2], self[3])
            }
        }
        ConstMethods: {
            /// Builds a vector from its components
            const new(x: N, y: N, z: N, w: N) -> Self {
                Vector::from_array([[x], [y], [z], [w]])
            }
        }
    }
);

impl<N: Number, const S: usize> From<[N; S]> for Vector<N, S> {
    fn from(value: [N; S]) -> Self {
        let mut vec = Vector::ZEROS;
        for i in 0..S {
            vec[i] = value[i]
        }
        vec
    }
}

impl<N: Number, const S: usize> From<Vector<N, S>> for [N; S] {
    fn from(value: Vector<N, S>) -> Self {
        let mut arr = [N::ZERO; S];
        for i in 0..S {
            arr[i] = value[i]
        }
        arr
    }
}

impl<N: Number, const C: usize> Add<[N; C]> for Vector<N, C> {
    type Output = Vector<N, C>;
    fn add(self, rhs: [N; C]) -> Self::Output {
        let mut new_vec = self;
        for i in 0..C {
            new_vec[i] += rhs[i]
        }
        new_vec
    }
}
impl<N: Number, const C: usize> Sub<[N; C]> for Vector<N, C> {
    type Output = Vector<N, C>;
    fn sub(self, rhs: [N; C]) -> Self::Output {
        let mut new_vec = self;
        for i in 0..C {
            new_vec[i] -= rhs[i]
        }
        new_vec
    }
}
