#[cfg(not(feature = "quaternion"))]
use super::EulerAngles;
use super::{CameraConvention, CameraVectors, Handedness};
use crate::prelude::*;
#[cfg(feature = "quaternion")]
use crate::quaternion::Quaternion;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct CameraTransform<F: Float> {
    /// Camera's `front`, `right` and `up` vectors.
    pub(super) vectors: CameraVectors<F>,

    /// Camera's position in 3d space
    pub position: Vector3<F>,

    /// Camera rotations in [`EulerAngles`] form
    /// It has:
    /// - `pitch`: Camera's Y rotation (up and down)
    /// - `yaw`: Camera's X rotation (left and right)
    /// - `roll`: Camera's local front axis
    #[cfg(not(feature = "quaternion"))]
    pub(super) rotations: EulerAngles<F>,
    /// Camera rotations in unit [`Quaternion`] form
    #[cfg(feature = "quaternion")]
    pub(super) rotations: Quaternion<F>,

    /// Depth range and handedness values that camera should
    /// follow when creating view & projection matrices
    pub camera_convention: CameraConvention,
}

impl<F: Float> CameraTransform<F> {
    #[cfg(not(feature = "quaternion"))]
    fn update_camera_euler(&mut self) {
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

    /// Set camera's yaw (left, right) angle
    #[cfg(not(feature = "quaternion"))]
    pub fn set_yaw(&mut self, yaw: F) {
        self.rotations.yaw = yaw;
        self.update_camera_euler();
    }
    /// Set camera's pitch (up, down) angle
    #[cfg(not(feature = "quaternion"))]
    pub fn set_pitch(&mut self, pitch: F) {
        self.rotations.pitch = pitch;
        self.update_camera_euler();
    }
    /// Set camera's roll (the local front vector rotation) angle
    #[cfg(not(feature = "quaternion"))]
    pub fn set_roll(&mut self, roll: F) {
        self.rotations.roll = roll;
        self.update_camera_euler();
    }
    /// Update camera's yaw (left, right) angle based on the previous value
    #[cfg(not(feature = "quaternion"))]
    pub fn update_yaw<C: FnOnce(F) -> F>(&mut self, closure: C) {
        self.rotations.yaw = closure(self.rotations.yaw);
        self.update_camera_euler();
    }
    /// Update camera's pitch (left, right) angle based on the previous value
    #[cfg(not(feature = "quaternion"))]
    pub fn update_pitch<C: FnOnce(F) -> F>(&mut self, closure: C) {
        self.rotations.pitch = closure(self.rotations.pitch);
        self.update_camera_euler();
    }
    /// Update camera's roll (the local front vector rotation) angle based on the previous value
    #[cfg(not(feature = "quaternion"))]
    pub fn update_roll<C: FnOnce(F) -> F>(&mut self, closure: C) {
        self.rotations.roll = closure(self.rotations.roll);
        self.update_camera_euler();
    }

    #[cfg(feature = "quaternion")]
    fn update_camera_quaternion(&mut self) {
        let base = CameraVectors::calculate_for(self.camera_convention.handedness);

        self.vectors = CameraVectors {
            front: self.rotations.rotate_vector(base.front),
            right: self.rotations.rotate_vector(base.right),
            up: self.rotations.rotate_vector(base.up),
        }
    }

    /// Set camera direction directly
    #[cfg(feature = "quaternion")]
    pub fn set_rotation(&mut self, axis: Vector3<F>, angle: F) {
        self.rotations = Quaternion::from_axis_angle(axis, angle);
        self.update_camera_quaternion();
    }

    /// Rotate around one of the camera's own axes (X = right, Y = up, Z = front in the base frame)
    #[cfg(feature = "quaternion")]
    pub fn rotate_local(&mut self, axis: Vector3<F>, angle: F) {
        self.rotations = self.rotations * Quaternion::from_axis_angle(axis, angle);
        self.update_camera_quaternion();
    }

    /// Rotate around a fixed world axis
    #[cfg(feature = "quaternion")]
    pub fn rotate_world(&mut self, axis: Vector3<F>, angle: F) {
        self.rotations = Quaternion::from_axis_angle(axis, angle) * self.rotations;
        self.update_camera_quaternion();
    }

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

    #[cfg(not(feature = "quaternion"))]
    pub const fn rotations(&self) -> EulerAngles<F> {
        self.rotations
    }

    #[cfg(feature = "quaternion")]
    pub const fn rotations(&self) -> Quaternion<F> {
        self.rotations
    }

    pub const fn vectors(&self) -> CameraVectors<F> {
        self.vectors
    }

    pub fn view_matrix(&self) -> Matrix4<F> {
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
}
