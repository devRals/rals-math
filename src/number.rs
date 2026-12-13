use crate::prelude::*;
use core::{fmt::Debug, ops::Neg};

/// [`Number`] is a marker trait for the types that reprsent an arithmetic number
/// All primitive types except `bool` and `char` implements this trait
pub trait Number: Scalar + Sized + Copy + Debug + Default {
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

#[cfg(feature = "std")]
pub trait Float: Number + SignedNumber + From<f32> + From<i16> {
    const PI: Self;

    fn inverse(self) -> Self;
    fn floorf(self) -> Self;
    fn ceilf(self) -> Self;
    fn roundf(self) -> Self;
    fn sqrtf(self) -> Self;
    fn hypotf(self, other: Self) -> Self;
    fn sinf(self) -> Self;
    fn cosf(self) -> Self;
    fn tanf(self) -> Self;
    fn atan2f(self, other: Self) -> Self;
    fn absf(self) -> Self;
}

#[cfg(feature = "std")]
macro_rules! impl_float {
    ($($t:ty => $pi: path),*) => {$(
        impl Float for $t {
            const PI: Self = $pi;

            fn inverse(self) -> Self { <$t>::recip(self) }
            fn floorf(self) -> Self { <$t>::floor(self) }
            fn ceilf(self) -> Self { <$t>::ceil(self) }
            fn roundf(self) -> Self { <$t>::round(self) }
            fn sqrtf(self) -> Self { <$t>::sqrt(self) }
            fn sinf(self) -> Self { <$t>::sin(self) }
            fn cosf(self) -> Self { <$t>::cos(self) }
            fn tanf(self) -> Self { <$t>::tan(self) }
            fn atan2f(self, other: Self) -> Self { <$t>::atan2(self, other) }
            fn hypotf(self, other: Self) -> Self { <$t>::hypot(self, other) }
            fn absf(self) -> Self { <$t>::abs(self) }
        }
    )*};
}

#[cfg(feature = "std")]
impl_float!(f32 => core::f32::consts::PI, f64 => core::f64::consts::PI);
