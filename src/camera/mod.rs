use crate::prelude::*;

mod orthographic;
mod perpective;

#[cfg(all(not(any(feature = "std", feature = "libm")), feature = "cam"))]
compile_error!("`cam` feature needs at least one of `libm` or `std` features on");

pub use orthographic::*;
pub use perpective::*;

/// Anything that can provide the matrices needed to render a scene.
pub trait Camera {
    /// The float type used by the matrices.
    type Scalar: Float;
    /// Matrix that moves the world into the camera's point of view.
    fn view_matrix(&self) -> Matrix4<Self::Scalar>;
    /// Matrix that projects camera space onto the screen.
    fn projection_matrix(&self) -> Matrix4<Self::Scalar>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CameraConvention {
    pub depth_range: DepthRange,
    pub handedness: Handedness,
}

/// Which coordinate system the camera uses. In left-handed, the camera looks down +Z
/// by default. In right-handed, it looks down -Z.#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Handedness {
    LeftHand,
    RightHand,
}

/// Depth range of clip space. `ZeroToOne` is used by Vulkan, Direct3D and wgpu.
/// `NegOneToOne` is used by OpenGL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DepthRange {
    ZeroToOne,
    NegOneToOne,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct CameraVectors<F: Float> {
    front: Vector3<F>,
    right: Vector3<F>,
    up: Vector3<F>,
}

impl<F: Float> CameraVectors<F> {
    pub(super) fn calculate_for(handedness: Handedness) -> CameraVectors<F> {
        match handedness {
            Handedness::LeftHand => Self::get_camera_vectors_for_lh(),
            Handedness::RightHand => Self::get_camera_vectors_for_rh(),
        }
    }

    fn get_camera_vectors_for_lh() -> CameraVectors<F> {
        let world_up = Vector3::Y;

        let front = Vector3::Z;
        let right = cross3d(world_up, front);
        let up = cross3d(front, right);

        CameraVectors { front, right, up }
    }

    fn get_camera_vectors_for_rh() -> CameraVectors<F> {
        let world_up = Vector3::Y;

        let front = -Vector3::Z;
        let right = cross3d(front, world_up);
        let up = cross3d(right, front);

        CameraVectors { front, right, up }
    }
}

/// Camera rotation in radians. `pitch` looks up/down, `yaw` looks left/right,
/// `roll` tilts around the viewing direction.
#[cfg(not(feature = "quaternion"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EulerRotations<F: Float> {
    pub pitch: F,
    pub yaw: F,
    pub roll: F,
}
/// Converts a vector into rotations: x is pitch, y is yaw and z is roll.
#[cfg(not(feature = "quaternion"))]
impl<F: Float> From<Vector3<F>> for EulerRotations<F> {
    fn from(value: Vector3<F>) -> Self {
        let (x, y, z) = value.xyz();

        EulerRotations {
            pitch: x,
            yaw: y,
            roll: z,
        }
    }
}
