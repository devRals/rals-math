use core::ops::*;

use crate::prelude::*;

pub type Vector<T, const S: usize> = Matrix<T, S, 1>;

/// Row vector methods
impl<const S: usize, N: Number> Vector<N, S> {
    pub const fn initial(val: N) -> Self {
        Vector::from_array([[val]; S])
    }

    pub fn dot(&self, rhs: Self) -> N {
        dot(self.nth_column_copied(1), rhs.nth_column_copied(1))
    }

    pub fn magnitude_squared(&self) -> N {
        self.into_iter().map(|&x| x * x).sum()
    }

    pub fn length_squared(&self) -> N {
        self.magnitude_squared()
    }
}

#[cfg(feature = "std")]
impl<const S: usize, F: Float> Vector<F, S> {
    pub fn magnitude(&self) -> F {
        F::sqrtf(self.magnitude_squared())
    }

    pub fn length(&self) -> F {
        self.magnitude()
    }

    pub fn normalized(&self) -> Self {
        *self / self.magnitude()
    }

    pub fn distance(&self, target: Self) -> F {
        let mut sum = F::ZERO;

        for (&x, y) in self.into_iter().zip(target) {
            let dist = x - y;
            let squared = dist * dist;
            sum += squared
        }

        sum.sqrtf()
    }
}

/// 2D Vector methods
impl<N: Number> Vector<N, 2> {
    pub fn cross(&self, rhs: Self) -> N {
        let (x, y) = self.xy();
        let a = [x, y];
        let (x, y) = rhs.xy();
        let b = [x, y];

        cross2d(a, b)
    }

    pub fn xy(&self) -> (N, N) {
        (self[0], self[1])
    }
}

/// 3D Vector methods
impl<N: Number> Vector<N, 3> {
    pub fn cross(&self, rhs: Self) -> Self {
        cross3d(self.nth_column_copied(1), rhs.nth_column_copied(1)).into()
    }

    pub fn xyz(&self) -> (N, N, N) {
        (self[0], self[1], self[2])
    }
}

impl<N: Number> Vector<N, 4> {
    pub fn xyzw(&self) -> (N, N, N, N) {
        (self[0], self[1], self[2], self[3])
    }
}

impl<N: Number, const S: usize> From<[N; S]> for Vector<N, S> {
    fn from(value: [N; S]) -> Self {
        let mut vec = Vector::zeros();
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
