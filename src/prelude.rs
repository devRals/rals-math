pub use crate::functions::*;
pub use crate::matrices::*;
pub use crate::number::*;
pub use crate::types::*;
pub use crate::vectors::*;

#[cfg(feature = "transform")]
pub use crate::transform::*;

#[cfg(feature = "cam")]
pub use crate::camera::*;

use core::iter::Sum;
use core::ops::*;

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
