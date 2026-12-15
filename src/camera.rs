use crate::prelude::*;

#[cfg(all(not(any(feature = "std", feature = "libm")), feature = "cam"))]
compile_error!("`cam` feature needs at least one of `libm` or `std` features on");

/// Anything that can provide the matrices needed to render a scene.
pub trait Camera {
    /// The float type used by the matrices.
    type Scalar: Float;
    /// Matrix that moves the world into the camera's point of view.
    fn view_matrix(&self) -> Matrix4<Self::Scalar>;
    /// Matrix that projects camera space onto the screen.
    fn projection_matrix(&self) -> Matrix4<Self::Scalar>;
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
struct CameraVectors<F: Float> {
    front: Vector3<F>,
    right: Vector3<F>,
    up: Vector3<F>,
}

/// Camera rotation in radians. `pitch` looks up/down, `yaw` looks left/right,
/// `roll` tilts around the viewing direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EulerRotations<F: Float> {
    pub pitch: F,
    pub yaw: F,
    pub roll: F,
}

/// Converts a vector into rotations: x is pitch, y is yaw and z is roll.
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
    rotations: EulerRotations<F>,

    fov: F,
    aspect: F,
    near: F,
    far: F,

    camera_convention: CameraConvention,
}

impl<F: Float> PerspectiveCamera<F> {
    /// Creates new [`PerspectiveCamera`] based on the given properties.
    /// Defaults [`PerspectiveCamera::near`] to 0.1 and [`PerspectiveCamera::far`] to the 500.0
    pub fn new(aspect: F, fov: F, handedness: Handedness, depth_range: DepthRange) -> Self {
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
            near: F::from(0.1).unwrap(),
            far: F::from(500.0).unwrap(),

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

    fn update_camera(&mut self) {
        let (sy, cy) = self.rotations.yaw.sin_cos();
        let (sp, cp) = self.rotations.pitch.sin_cos();
        let (sr, cr) = self.rotations.roll.sin_cos();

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

    pub fn set_yaw(&mut self, yaw: F) {
        self.rotations.yaw = yaw;
        self.update_camera();
    }
    pub fn set_pitch(&mut self, pitch: F) {
        self.rotations.pitch = pitch;
        self.update_camera();
    }
    pub fn set_roll(&mut self, roll: F) {
        self.rotations.roll = roll;
        self.update_camera();
    }

    pub fn look_at(&mut self, target: Vector3<F>) {}

    /// Moves the camera along its own up direction by `distance`.
    /// Pass a negative paramter to go down
    pub fn move_up(&mut self, distance: F) {
        self.position += self.vectors.up * distance;
    }

    /// Moves the camera along its own right direction by `distance`.
    /// Pass a negative paramter to go left
    pub fn move_right(&mut self, distance: F) {
        self.position += self.vectors.right * distance;
    }

    /// Moves the camera along its own forward direction by `distance`.
    /// Pass a negative paramter to go backward
    pub fn move_forward(&mut self, distance: F) {
        self.position += self.vectors.front * distance;
    }

    /// Moves the camera along the fixed world X axis by `distance`,
    /// ignoring where the camera is looking.
    pub fn move_world_x(&mut self, distance: F) {
        self.position += Vector3::X * distance;
    }

    /// Moves the camera along the fixed world Y axis by `distance`,
    /// ignoring where the camera is looking.
    pub fn move_world_y(&mut self, distance: F) {
        self.position += Vector3::Y * distance;
    }

    /// Moves the camera along the fixed world Z axis by `distance`,
    /// ignoring where the camera is looking.
    pub fn move_world_z(&mut self, distance: F) {
        self.position += Vector3::Z * distance;
    }

    /// Sets the vertical field of view, in radians.
    pub const fn set_fov(&mut self, fov: F) {
        self.fov = fov
    }

    /// Sets the aspect ratio (width / height). Call it when the window is resized.
    pub const fn set_aspect(&mut self, aspect: F) {
        self.aspect = aspect
    }
    /// Sets the near and far clipping planes. Things outside this range are not drawn.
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
