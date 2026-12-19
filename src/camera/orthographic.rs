use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Frustum<F: Float> {
    left: F,
    right: F,
    top: F,
    bottom: F,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct OrthographicCamera<F: Float> {
    vectors: CameraVectors<F>,

    frustum: Frustum<F>,
    pub position: Vector3<F>,

    near: F,
    far: F,

    camera_convention: CameraConvention,
}

impl<F: Float> OrthographicCamera<F> {
    pub fn new(left: F, right: F, bottom: F, top: F) -> Self {
        OrthographicCamera {
            vectors: CameraVectors::calculate_for(Handedness::LeftHand),
            frustum: Frustum {
                left,
                right,
                bottom,
                top,
            },
            position: Vector3::ZEROS,

            near: F::from(0.1).unwrap(),
            far: F::from(500.0).unwrap(),

            camera_convention: CameraConvention {
                depth_range: DepthRange::ZeroToOne,
                handedness: Handedness::LeftHand,
            },
        }
    }

    pub const fn set_frustum(&mut self, frustum: Frustum<F>) {
        self.frustum = frustum;
    }

    pub const fn set_near_far(&mut self, near: F, far: F) {
        self.near = near;
        self.far = far;
    }

    pub fn set_camera_convention(&mut self, convention: CameraConvention) {
        self.camera_convention = convention;
        self.vectors = CameraVectors::calculate_for(convention.handedness)
    }
}

impl<F: Float> Camera for OrthographicCamera<F> {
    type Scalar = F;
    fn view_matrix(&self) -> Matrix4<Self::Scalar> {
        match self.camera_convention.handedness {
            Handedness::LeftHand => look_at_lh(
                self.position,
                self.position + self.vectors.front,
                self.vectors.up,
            ),
            Handedness::RightHand => look_at_rh(
                self.position,
                self.position + self.vectors.front,
                self.vectors.up,
            ),
        }
    }

    fn projection_matrix(&self) -> Matrix4<Self::Scalar> {
        let Frustum {
            left,
            right,
            top,
            bottom,
        } = self.frustum;
        let (near, far) = (self.near, self.far);

        use DepthRange as D;
        use Handedness as H;

        match (
            self.camera_convention.handedness,
            self.camera_convention.depth_range,
        ) {
            (H::LeftHand, D::NegOneToOne) => ortho_lh_no(left, right, bottom, top, near, far),
            (H::LeftHand, D::ZeroToOne) => ortho_lh_zo(left, right, bottom, top, near, far),
            (H::RightHand, D::NegOneToOne) => ortho_rh_no(left, right, bottom, top, near, far),
            (H::RightHand, D::ZeroToOne) => ortho_rh_zo(left, right, bottom, top, near, far),
        }
    }
}
