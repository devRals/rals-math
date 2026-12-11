use crate::prelude::*;

pub trait Transformation {
    type Float: Float;
    fn translate(&mut self, location: Vector3<Self::Float>) {
        self.transform_mut().translate(location);
    }
    fn rotate(&mut self, angle: Self::Float, axis: Vector3<Self::Float>) {
        self.transform_mut().rotate(angle, axis);
    }
    fn scale(&mut self, size: Vector3<Self::Float>) {
        self.transform_mut().scale(size);
    }

    fn model_matrix(&self) -> SquareMatrix<Self::Float, 4> {
        self.transform().model_matrix()
    }

    fn transform_mut(&mut self) -> &mut Transform<Self::Float>;
    fn transform(&self) -> Transform<Self::Float>;
}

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
    pub const fn new(translation: Vector3<F>, rotation: Vector3<F>, scale: Vector3<F>) -> Self {
        Self {
            translation,
            scale,
            rotation,
        }
    }
}

impl<F: Float> Transformation for Transform<F> {
    type Float = F;
    fn translate(&mut self, location: Vector3<Self::Float>) {
        self.translation = location
    }

    fn scale(&mut self, size: Vector3<Self::Float>) {
        self.scale = size
    }

    fn rotate(&mut self, angle: Self::Float, axis: Vector3<Self::Float>) {
        self.rotation = axis.normalized_or_zero() * angle
    }

    fn model_matrix(&self) -> SquareMatrix<Self::Float, 4> {
        Matrix::new_translation(self.translation)
            * Matrix::new_rotation(self.rotation)
            * Matrix::new_scaling(self.scale)
    }

    fn transform(&self) -> Transform<Self::Float> {
        *self
    }

    fn transform_mut(&mut self) -> &mut Transform<Self::Float> {
        self
    }
}
