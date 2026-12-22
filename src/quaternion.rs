use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Quaternion<F: Float> {
    pub w: F,
    pub v: Vector3<F>,
}

impl<F: Float> Quaternion<F> {
    pub const ZEROS: Quaternion<F> = Quaternion {
        w: F::ZERO,
        v: Vector3::ZEROS,
    };

    pub const IDENTITY: Quaternion<F> = Quaternion {
        w: F::ONE,
        v: Vector3::ZEROS,
    };

    pub fn from_axis_angle(axis: Vector3<F>, angle: F) -> Quaternion<F> {
        let two = F::from(2.0).unwrap();
        let half_angle = angle / two;
        let axis = axis.normalized();

        Quaternion {
            w: half_angle.cos(),
            v: axis * half_angle.sin(),
        }
    }

    pub fn rotate_vector(&self, v: Vector3<F>) -> Vector3<F> {
        let p = Quaternion { w: F::ZERO, v };
        let q = self.normalized();

        let result = q * p * q.conjugate();

        result.v
    }

    pub fn rotate_vector_with_matrix(&self, v: Vector3<F>) -> Vector3<F> {
        self.to_matrix3() * v
    }

    pub fn magnitude_squared(self) -> F {
        magnitude_squared(self)
    }

    pub fn magnitude(self) -> F {
        magnitude(self)
    }

    pub fn conjugate(&self) -> Quaternion<F> {
        Quaternion {
            w: self.w,
            v: -self.v,
        }
    }

    pub fn inverse(&self) -> Quaternion<F> {
        let mag_sq = self.magnitude_squared();

        self.conjugate() / mag_sq
    }

    pub fn normalized(self) -> Quaternion<F> {
        normalized(self)
    }

    #[rustfmt::skip]
    pub fn to_matrix3(&self) -> Matrix3<F> {
        let q = self.normalized();

        let (w, x, y, z) = (q.w, q.v[0], q.v[1], q.v[2]);

        let two = F::from(2).unwrap();

        Matrix3::from_array([
            [F::ONE - two*(y*y + z*z), two*(x*y - w*z),          two*(x*z + w*y)],
            [two*(x*y + w*z),          F::ONE - two*(x*x + z*z), two*(y*z - w*x)],
            [two*(x*z - w*y),          two*(y*z + w*x),          F::ONE - two*(x*x + y*y)],
        ])
    }

    #[rustfmt::skip]
    pub fn to_matrix4(&self) -> Matrix4<F> {
        let m = self.to_matrix3();

        Matrix4::from_array([
            [m[(0, 0)], m[(0, 1)], m[(0, 2)], F::ZERO],
            [m[(1, 0)], m[(1, 1)], m[(1, 2)], F::ZERO],
            [m[(2, 0)], m[(2, 1)], m[(2, 2)], F::ZERO],
            [F::ZERO,   F::ZERO,   F::ZERO,   F::ONE],
        ])
    }
}

impl<F: Float> Default for Quaternion<F> {
    fn default() -> Self {
        Quaternion::IDENTITY
    }
}

impl<F: Float> Add<Quaternion<F>> for Quaternion<F> {
    type Output = Quaternion<F>;
    fn add(self, rhs: Self) -> Self::Output {
        Quaternion {
            w: self.w + rhs.w,
            v: self.v + rhs.v,
        }
    }
}

impl<F: Float> Sub<Quaternion<F>> for Quaternion<F> {
    type Output = Quaternion<F>;
    fn sub(self, rhs: Self) -> Self::Output {
        Quaternion {
            w: self.w - rhs.w,
            v: self.v - rhs.v,
        }
    }
}

impl<F: Float> Mul<F> for Quaternion<F> {
    type Output = Quaternion<F>;
    fn mul(self, rhs: F) -> Self::Output {
        Quaternion {
            w: self.w * rhs,
            v: self.v * rhs,
        }
    }
}

impl<F: Float> Mul<Quaternion<F>> for Quaternion<F> {
    type Output = Quaternion<F>;
    fn mul(self, rhs: Quaternion<F>) -> Self::Output {
        Quaternion {
            w: self.w * rhs.w - dot(self.v, rhs.v),
            v: cross3d(self.v, rhs.v) + rhs.v * self.w + self.v * rhs.w,
        }
    }
}

impl<F: Float> Div<F> for Quaternion<F> {
    type Output = Quaternion<F>;
    fn div(self, rhs: F) -> Self::Output {
        Quaternion {
            w: self.w / rhs,
            v: self.v / rhs,
        }
    }
}

impl<F: Float> From<Vector3<F>> for Quaternion<F> {
    fn from(value: Vector3<F>) -> Quaternion<F> {
        Quaternion {
            w: F::ZERO,
            v: value,
        }
    }
}

impl<F: Float> From<Vector4<F>> for Quaternion<F> {
    fn from(value: Vector4<F>) -> Quaternion<F> {
        Quaternion {
            w: value[0],
            v: vec3(value[1], value[2], value[3]),
        }
    }
}

impl<F: Float> From<Quaternion<F>> for Vector4<F> {
    fn from(value: Quaternion<F>) -> Self {
        Vector4::new(value.w, value.v[0], value.v[1], value.v[2])
    }
}
