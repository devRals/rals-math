use crate::prelude::*;

pub trait Camera {
    type Scalar: Float;
    fn view_matrix(&self) -> Matrix4<Self::Scalar>;
    fn projection_matrix(&self) -> Matrix4<Self::Scalar>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Handedness {
    LeftHand,
    RightHand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DepthRange {
    ZeroToOne,
    NegOneToOne,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CameraVectors<F: Float> {
    front: Vector3<F>,
    right: Vector3<F>,
    up: Vector3<F>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EulerRotations<F: Float> {
    pub pitch: F,
    pub yaw: F,
    pub roll: F,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CameraConvention {
    depth_range: DepthRange,
    handedness: Handedness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PerspectiveCamera<F: Float> {
    vectors: CameraVectors<F>,

    pub position: Vector3<F>,
    pub rotations: EulerRotations<F>,

    fov: F,
    aspect: F,
    near: F,
    far: F,

    camera_convention: CameraConvention,
}

impl<F: Float> PerspectiveCamera<F> {
    /// Creates new [`PerspectiveCamera`] based on the given properties.
    /// Defaults [`PerspectiveCamera::near`] to 0.1 and [`PerspectiveCamera::far`] to the 500.0
    pub fn new(fov: F, aspect: F, handedness: Handedness, depth_range: DepthRange) -> Self {
        PerspectiveCamera {
            position: Vector3::ZEROS,

            vectors: PerspectiveCamera::get_camera_vectors_for(handedness),
            rotations: EulerRotations {
                pitch: F::ZERO,
                yaw: F::ZERO,
                roll: F::ZERO,
            },

            fov,
            aspect,
            near: F::from(0.1),
            far: F::from(500.0),

            camera_convention: CameraConvention {
                handedness,
                depth_range,
            },
        }
    }

    fn get_camera_vectors_for(handedness: Handedness) -> CameraVectors<F> {
        match handedness {
            Handedness::LeftHand => PerspectiveCamera::get_camera_vectors_for_lh(),
            Handedness::RightHand => PerspectiveCamera::get_camera_vectors_for_rh(),
        }
    }

    /// Re-Calculates the camera vectors based on the changed camera properties
    /// This methods should be called at the end of the render-loop if one exists
    ///
    /// Example:
    /// ```
    /// # use rals_math::prelude::*;
    ///
    /// # const π: f32 = core::f32::consts::PI;
    /// # fn main() {
    /// let mut cam = PerspectiveCamera::new(π / 2.0, 800.0 / 600.0, Handedness::RightHand, DepthRange::NegOneToOne);
    ///
    /// // Game loop
    /// loop {
    ///     cam.position += Vector3::new(1.0, 2.0, 5.0);
    ///     cam.rotations.roll += π / 32.0;
    ///     
    ///     // Re-calculate the camera vectors (front, up, right vectors) based on the new camera
    ///     // values
    ///     cam.update_camera();
    ///     # break;
    /// }
    ///
    /// # }
    /// ```
    pub fn update_camera(&mut self) {
        let (sy, cy) = (self.rotations.yaw.sinf(), self.rotations.yaw.cosf());
        let (sp, cp) = (self.rotations.pitch.sinf(), self.rotations.pitch.cosf());
        let (sr, cr) = (self.rotations.roll.sinf(), self.rotations.roll.cosf());

        // yaw = 0, pitch = 0 must match the default front of each handedness
        let fz = match self.camera_convention.handedness {
            Handedness::LeftHand => cy * cp,
            Handedness::RightHand => -(cy * cp),
        };
        let front = Vector3::new(sy * cp, sp, fz);

        let world_up = Vector3::Y;
        let right = match self.camera_convention.handedness {
            Handedness::LeftHand => cross3d(world_up, front),
            Handedness::RightHand => cross3d(front, world_up),
        }
        .normalized_or(Vector3::X);
        let up = match self.camera_convention.handedness {
            Handedness::LeftHand => cross3d(front, right),
            Handedness::RightHand => cross3d(right, front),
        };

        // roll = spin right/up around front
        self.vectors = CameraVectors {
            front,
            right: right * cr + up * sr,
            up: up * cr - right * sr,
        };
    }

    pub const fn set_fov(&mut self, fov: F) {
        self.fov = fov
    }

    pub const fn set_aspect(&mut self, aspect: F) {
        self.aspect = aspect
    }

    pub const fn set_near_far(&mut self, near: F, far: F) {
        self.near = near;
        self.far = far;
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

impl<F: Float> Camera for PerspectiveCamera<F> {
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
        match (
            self.camera_convention.handedness,
            self.camera_convention.depth_range,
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
