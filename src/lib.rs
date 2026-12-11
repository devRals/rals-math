#![cfg_attr(not(feature = "std"), no_std)]

#[macro_use]
pub(crate) mod macros;
mod functions;
pub mod matrices;
pub(crate) mod number;
pub mod prelude;
mod types;
pub mod vectors;

#[cfg(feature = "transform")]
pub mod transform;

#[cfg(feature = "cam")]
pub mod camera;

pub use functions::*;
