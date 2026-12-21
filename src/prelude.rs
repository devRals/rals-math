pub use core::ops::{Add, Div, Mul, Rem, Sub};

pub use crate::functions::*;
pub use crate::matrices::*;
pub use crate::number::*;
pub use crate::vectors::*;

// #[cfg(feature = "transform")]
// pub use crate::transform::*;
//
// #[cfg(feature = "cam")]
// pub use crate::camera::*;
//
// #[cfg(feature = "quaternion")]
// pub use crate::quaternion::*;

use core::iter::Sum;
use core::ops::{AddAssign, DivAssign, MulAssign, SubAssign};

pub trait Scalar:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + PartialOrd
    + PartialEq
    + Sum
{
}
