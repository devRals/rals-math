use crate::prelude::*;

#[cfg(all(not(any(feature = "std", feature = "libm")), feature = "transform"))]
compile_error!("`transform` feature needs at least one of `libm` or `std` features on");

/// Implemented by anything that has a [`Transform`] (position, rotation, scale),
/// such as game objects. Only `transform` and `transform_mut` must be written.
/// The other methods have default implementations that forward to the transform.
pub trait Transformation {
    /// The float type used by the transform.
    type Scalar: Float;

    /// Sets the translation. (On a plain [`Transform`] this replaces, not adds.)
    fn translate(&mut self, location: Vector3<Self::Scalar>) {
        self.transform_mut().translate(location);
    }

    /// Sets the rotation from an `axis` and an `angle` in radians.
    fn rotate(&mut self, angle: Self::Scalar, axis: Vector3<Self::Scalar>) {
        self.transform_mut().rotate(angle, axis);
    }
    /// Sets the scale on each axis.
    fn scale(&mut self, size: Vector3<Self::Scalar>) {
        self.transform_mut().scale(size);
    }

    /// Returns the 4x4 matrix that places the object in the world.
    fn model_matrix(&self) -> SquareMatrix<Self::Scalar, 4> {
        self.transform().model_matrix()
    }

    /// Mutable access to the underlying transform.
    fn transform_mut(&mut self) -> &mut Transform<Self::Scalar>;

    /// Returns a copy of the underlying transform.
    fn transform(&self) -> Transform<Self::Scalar>;
}

/// Position, rotation and scale of an object in 3D space.
/// `rotation` is an axis-angle vector: its direction is the axis, its length is
/// the angle in radians. The default is no movement, no rotation, scale of one.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Transform<F: Float> {
    pub translation: Vector3<F>,
    pub rotation: Vector3<F>,
    pub scale: Vector3<F>,
}

impl<F: Float> Default for Transform<F> {
    fn default() -> Self {
        Self::new(Vector3::ZEROS, Vector3::ZEROS, Vector3::ONES)
    }
}

impl<F: Float> Transform<F> {
    /// Creates a transform from its translation, rotation and scale.
    pub const fn new(translation: Vector3<F>, rotation: Vector3<F>, scale: Vector3<F>) -> Self {
        Self {
            translation,
            scale,
            rotation,
        }
    }
}

impl<F: Float> Transformation for Transform<F> {
    type Scalar = F;
    fn translate(&mut self, location: Vector3<Self::Scalar>) {
        self.translation = location
    }

    fn scale(&mut self, size: Vector3<Self::Scalar>) {
        self.scale = size
    }

    fn rotate(&mut self, angle: Self::Scalar, axis: Vector3<Self::Scalar>) {
        self.rotation = axis.normalized_or_zero() * angle
    }

    /// Builds the model matrix as `Translation * Rotation * Scale`,
    /// so the object is scaled first, then rotated, then moved.
    fn model_matrix(&self) -> SquareMatrix<Self::Scalar, 4> {
        Matrix::new_translation(self.translation)
            * Matrix::new_rotation(self.rotation)
            * Matrix::new_scaling(self.scale)
    }

    fn transform(&self) -> Transform<Self::Scalar> {
        *self
    }

    fn transform_mut(&mut self) -> &mut Transform<Self::Scalar> {
        self
    }
}
