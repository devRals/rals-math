pub use crate::functions::*;
pub use crate::matrices::*;
pub use crate::number::*;
pub use crate::types::*;
pub use crate::vectors::*;

#[cfg(feature = "transformation")]
pub use crate::transformation::*;

use core::iter::Sum;
use core::ops::*;

pub trait Scalar:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + PartialOrd
    + PartialEq
    + Sum
{
}

pub trait AsArray {
    type Inner;
    fn as_array<const N: usize>(self) -> [Self::Inner; N];
}
