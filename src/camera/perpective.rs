#[cfg(not(feature = "quaternion"))]
use super::EulerAngles;
use super::{Camera, CameraConvention, CameraTransform, CameraVectors, DepthRange, Handedness};
use crate::prelude::*;
#[cfg(feature = "quaternion")]
use crate::quaternion::Quaternion;

/// A perspective camera for rendering 3d space onto 2d display
/// Camera convention is `handedness = LeftHand` and `depth_range = ZeroToOne` by default (wgpu standard)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct PerspectiveCamera<F: Float> {
    /// A camera transform struct for representing the position, direction vectors etc. of the camera
    pub transform: CameraTransform<F>,

    /// "Field of View" tells how wide camera can see
    pub fov: F,
    /// Aspect Ratio = width / height ratio of display
    pub aspect: F,
    /// Near limit camera can see. Defaults to 0.1
    pub near: F,
    /// Far limit camera can see. Defaults to 500.0
    pub far: F,
}

impl<F: Float> PerspectiveCamera<F> {
    /// Creates new [`PerspectiveCamera`] based on the given properties.
    /// Defaults [`PerspectiveCamera::near`] to 0.1 and [`PerspectiveCamera::far`] to the 500.0
    pub fn new(aspect: F, fov: F, near: F, far: F) -> Self {
        PerspectiveCamera {
            transform: CameraTransform {
                position: Vector3::ZEROS,

                vectors: CameraVectors::calculate_for(Handedness::LeftHand),
                #[cfg(not(feature = "quaternion"))]
                rotations: EulerAngles {
                    pitch: F::ZERO,
                    yaw: F::ZERO,
                    roll: F::ZERO,
                },
                #[cfg(feature = "quaternion")]
                rotations: Quaternion::IDENTITY,

                camera_convention: CameraConvention {
                    handedness: Handedness::LeftHand,
                    depth_range: DepthRange::ZeroToOne,
                },
            },

            fov,
            aspect,
            near,
            far,
        }
    }
}

impl<F: Float> Camera for PerspectiveCamera<F> {
    type Scalar = F;
    fn view_matrix(&self) -> Matrix4<Self::Scalar> {
        self.transform.view_matrix()
    }

    fn projection_matrix(&self) -> Matrix4<Self::Scalar> {
        match (
            self.transform.camera_convention.handedness,
            self.transform.camera_convention.depth_range,
        ) {
            (Handedness::LeftHand, DepthRange::ZeroToOne) => {
                perspective_lh_zo(self.aspect, self.fov, self.near, self.far)
            }
            (Handedness::LeftHand, DepthRange::NegOneToOne) => {
                perspective_lh_no(self.aspect, self.fov, self.near, self.far)
            }
            (Handedness::RightHand, DepthRange::ZeroToOne) => {
                perspective_rh_zo(self.aspect, self.fov, self.near, self.far)
            }
            (Handedness::RightHand, DepthRange::NegOneToOne) => {
                perspective_rh_no(self.aspect, self.fov, self.near, self.far)
            }
        }
    }
}
