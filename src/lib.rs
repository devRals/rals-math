//! # rals_math
//!
//! A small, generic linear algebra library for graphics and games.
//!
//! It provides const-generic [`matrices::Matrix`] and [`vectors::Vector`] types,
//! shader-style helper functions (`mix`, `clamp`, `smoothstep`, ...), and, behind
//! feature flags, 3D transforms (`transform`) and a perspective camera (`cam`).
//!
//! ## Features
//! - `std`: use the standard library for float math.
//! - `libm`: use `libm` for float math (`no_std` friendly). Cannot be combined with `std`.
//! - `transform`: enables the `transform` module. Needs `std` or `libm`.
//! - `cam`: enables the `camera` module and view/projection functions. Needs `std` or `libm`.
//!
//! Matrices are stored in row-major order and vectors are column vectors.

#![cfg_attr(not(feature = "std"), no_std)]

#[macro_use]
pub(crate) mod macros;
mod alises;
pub mod functions;
pub mod matrices;
pub mod number;
pub mod prelude;
pub mod vectors;

#[cfg(feature = "transform")]
pub mod transform;

#[cfg(feature = "cam")]
pub mod camera;

#[cfg(feature = "quaternion")]
pub mod quaternion;
