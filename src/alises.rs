pub use crate::prelude::*;

pub type FMatrix<const R: usize, const C: usize> = Matrix<f32, R, C>;
pub type DMatrix<const R: usize, const C: usize> = Matrix<f64, R, C>;
pub type IMatrix<const R: usize, const C: usize> = Matrix<i64, R, C>;
pub type UMatrix<const R: usize, const C: usize> = Matrix<u64, R, C>;
pub type ByteMatrix<const R: usize, const C: usize> = Matrix<u8, R, C>;

pub type SquareMatrix<T, const S: usize> = Matrix<T, S, S>;

pub type Matrix2<T> = SquareMatrix<T, 2>;
pub type Matrix3<T> = SquareMatrix<T, 3>;
pub type Matrix4<T> = SquareMatrix<T, 4>;

pub type FVector<const S: usize> = Vector<f32, S>;
pub type DVector<const S: usize> = Vector<f64, S>;

pub type Vector2<N> = Vector<N, 2>;
pub type Vector3<N> = Vector<N, 3>;
pub type Vector4<N> = Vector<N, 4>;

pub type FVector2 = Vector2<f32>;
pub type FVector3 = Vector3<f32>;
pub type FVector4 = Vector4<f32>;

pub type DVector2 = Vector2<f64>;
pub type DVector3 = Vector3<f64>;
pub type DVector4 = Vector4<f64>;
