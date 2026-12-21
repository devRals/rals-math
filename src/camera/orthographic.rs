#[cfg(not(feature = "quaternion"))]
use super::EulerAngles;
use super::{Camera, CameraConvention, CameraTransform, CameraVectors, DepthRange, Handedness};
use crate::prelude::*;
#[cfg(feature = "quaternion")]
use crate::quaternion::Quaternion;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Frustum<F: Float> {
    left: F,
    right: F,
    top: F,
    bottom: F,
    near: F,
    far: F,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct OrthographicCamera<F: Float> {
    pub transform: CameraTransform<F>,

    pub frustum: Frustum<F>,
}

impl<F: Float> OrthographicCamera<F> {
    pub fn new(left: F, right: F, bottom: F, top: F) -> Self {
        OrthographicCamera {
            transform: CameraTransform {
                vectors: CameraVectors::calculate_for(Handedness::LeftHand),
                position: Vector3::ZEROS,
                #[cfg(feature = "quaternion")]
                rotations: Quaternion::IDENTITY,
                #[cfg(not(feature = "quaternion"))]
                rotations: EulerAngles {
                    yaw: F::ZERO,
                    pitch: F::ZERO,
                    roll: F::ZERO,
                },

                camera_convention: CameraConvention {
                    depth_range: DepthRange::ZeroToOne,
                    handedness: Handedness::LeftHand,
                },
            },
            frustum: Frustum {
                left,
                right,
                bottom,
                top,
                near: F::from(0.1).unwrap(),
                far: F::from(500.0).unwrap(),
            },
        }
    }
}

impl<F: Float> Camera for OrthographicCamera<F> {
    type Scalar = F;
    fn view_matrix(&self) -> Matrix4<Self::Scalar> {
        self.transform.view_matrix()
    }

    fn projection_matrix(&self) -> Matrix4<Self::Scalar> {
        let Frustum {
            left,
            right,
            top,
            bottom,
            near,
            far,
        } = self.frustum;
        use DepthRange as D;
        use Handedness as H;

        match (
            self.transform.camera_convention.handedness,
            self.transform.camera_convention.depth_range,
        ) {
            (H::LeftHand, D::NegOneToOne) => ortho_lh_no(left, right, bottom, top, near, far),
            (H::LeftHand, D::ZeroToOne) => ortho_lh_zo(left, right, bottom, top, near, far),
            (H::RightHand, D::NegOneToOne) => ortho_rh_no(left, right, bottom, top, near, far),
            (H::RightHand, D::ZeroToOne) => ortho_rh_zo(left, right, bottom, top, near, far),
        }
    }
}
