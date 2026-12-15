use crate::prelude::*;
use core::{fmt::Debug, ops::Neg};

/// [`Number`] is a marker trait for the types that reprsent an arithmetic number
/// All primitive types except `bool` and `char` implements this trait
pub trait Number:
    Scalar + Sized + Copy + Debug + Default + bytemuck::Pod + bytemuck::Zeroable
{
    const ZERO: Self;
    const ONE: Self;
}

pub trait SignedNumber: Number + Neg<Output = Self> {}

macro_rules! impl_number {
    ($($ty:ty);* $(;)?) => {
        $(
            impl Scalar for $ty {}
            impl Number for $ty {
                const ZERO: Self = 0 as _;
                const ONE: Self = 1 as _;
            }
        )*
    };
}

impl_number!(
    isize; usize;
    i8; i16; i32; i64; i128;
    u8; u16; u32; u64; u128;
    f32; f64
);

impl SignedNumber for isize {}
impl SignedNumber for i8 {}
impl SignedNumber for i16 {}
impl SignedNumber for i32 {}
impl SignedNumber for i64 {}
impl SignedNumber for i128 {}

impl SignedNumber for f32 {}
impl SignedNumber for f64 {}

#[cfg(any(feature = "std", feature = "libm"))]
pub trait Float: num_traits::Float + num_traits::FloatConst + Number + SignedNumber {}

#[cfg(any(feature = "std", feature = "libm"))]
impl Float for f32 {}
#[cfg(any(feature = "std", feature = "libm"))]
impl Float for f64 {}
