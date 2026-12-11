use core::ops::*;

use crate::prelude::*;

pub type Vector<T, const S: usize> = Matrix<T, S, 1>;

/// Row vector methods
impl<const S: usize, N: Number> Vector<N, S> {
    pub const fn initial(val: N) -> Self {
        Vector::from_array([[val]; S])
    }

    pub fn dot(self, rhs: Self) -> N {
        dot(self, rhs)
    }

    pub fn magnitude_squared(self) -> N {
        magnitude_squared(self)
    }

    pub fn length_squared(self) -> N {
        magnitude_squared(self)
    }

    pub fn distance_squared(self, target: Self) -> N {
        distance_squared(self, target)
    }
}

#[cfg(feature = "std")]
impl<const S: usize, F: Float> Vector<F, S> {
    pub fn magnitude(self) -> F {
        magnitude(self)
    }

    pub fn length(self) -> F {
        magnitude(self)
    }

    /// # Safety
    /// Make sure [`Vector::magnitude`] returns a none-zero value
    /// otherwise the vector gets "poisened" with `NaN`
    /// Try using one of these methods instead:
    /// - [`Self::try_normalized`]
    /// - [`Self::normalized_or`]
    /// - [`Self::normalized_or_self`]
    /// - [`Self::normalized_or_zero`]
    pub fn normalized(self) -> Self {
        normalize(self)
    }

    pub fn try_normalized(self) -> Option<Self> {
        try_normalized(self)
    }

    pub fn normalized_or(self, fallback: Self) -> Self {
        normalized_or(self, fallback)
    }

    pub fn normalized_or_zero(self) -> Self {
        normalized_or_zero(self)
    }

    pub fn normalized_or_self(self) -> Self {
        normalized_or(self, self)
    }

    pub fn distance(self, target: Self) -> F {
        distance(self, target)
    }
}

vector_impl!(
    {
        Dimension: 2,
        Consts: {
            X = Vector2::from_array([[N::ONE], [N::ZERO]]);
            Y = Vector2::from_array([[N::ZERO], [N::ONE]]);
        }
        Methods: {
            upgrade(&self, z: N) -> Vector3<N> {
                Vector3::from_array([[self[0]], [self[1]], [z]])
            }

            cross(&self, rhs: Self) -> N {
                cross2d(*self, rhs)
            }

            xy(&self) -> (N, N) {
                (self[0], self[1])
            }
        }
        ConstMethods: {
            const new(x: N, y: N) -> Self {
                Vector::from_array([[x], [y]])
            }
        }
    }
    {
        Dimension: 3,
        Consts: {
            X = Vector3::from_array([[N::ONE], [N::ZERO], [N::ZERO]]);
            Y = Vector3::from_array([[N::ZERO], [N::ONE], [N::ZERO]]);
            Z = Vector3::from_array([[N::ZERO], [N::ZERO], [N::ONE]]);
        }
        Methods: {
            upgrade(&self, w: N) -> Vector4<N> {
                Vector4::from_array([[self[0]], [self[1]], [self[2]], [w]])
            }

            truncate(&self) -> Vector2<N> {
                Vector2::from_array([[self[0]],[self[1]]])
            }

            xyz(&self) -> (N, N, N) {
                (self[0], self[1], self[2])
            }
        }
        ConstMethods: {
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
            truncate(&self) -> Vector3<N> {
                Vector3::from_array([[self[0]], [self[1]], [self[2]]])
            }


            xyzw(&self) -> (N, N, N, N) {
                (self[0], self[1], self[2], self[3])
            }
        }
        ConstMethods: {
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
