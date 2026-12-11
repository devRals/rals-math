use crate::prelude::*;

pub trait Camera {
    type Scalar: Float;
    fn view_matrix(&self) -> Matrix4<Self::Scalar>;
    fn projection_matrix(&self) -> Matrix4<Self::Scalar>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum UnitVectorStandard {
    LeftHand,
    RightHand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PerpectiveCamera<F: Float> {
    pub position: Vector3<F>,

    pub fov: F,
    pub aspect: F,

    pub front: Vector3<F>,
    pub up: Vector3<F>,
    pub right: Vector3<F>,

    pub pitch: F,
    pub yaw: F,
    pub roll: F,

    standard: UnitVectorStandard,
}

impl<F: Float> PerpectiveCamera<F> {
    pub fn new_lh(fov: F, aspect: F) -> PerpectiveCamera<F> {
        let position = Vector3::ZEROS;
        let world_up = Vector3::Y;

        let front = Vector3::Z;
        let right = cross3d(world_up, front);
        let up = cross3d(front, right);

        PerpectiveCamera {
            position,

            fov,
            aspect,

            front,
            right,
            up,

            pitch: F::ZERO,
            yaw: F::ZERO,
            roll: F::ZERO,

            standard: UnitVectorStandard::LeftHand,
        }
    }

    pub fn new_rh(fov: F, aspect: F) -> PerpectiveCamera<F> {
        let position = Vector3::ZEROS;
        let world_up = Vector3::Y;

        let front = -Vector3::Z;
        let right = cross3d(front, world_up);
        let up = cross3d(right, front);

        PerpectiveCamera {
            position,

            fov,
            aspect,

            front,
            right,
            up,

            pitch: F::ZERO,
            yaw: F::ZERO,
            roll: F::ZERO,

            standard: UnitVectorStandard::RightHand,
        }
    }

    pub fn update_camera(&mut self) {
        let direction = Vector3::new(
            self.yaw.cosf() * self.pitch.cosf(),
            self.pitch.sinf(),
            self.yaw.sinf() * self.pitch.cosf(),
        );
        self.front = normalize(direction);

        let (roll_c, roll_s) = (self.roll.cosf(), self.roll.sinf());
        let world_up = Vector3::Y;
        let right = normalize(cross3d(self.front, world_up));
        let up = normalize(cross3d(right, self.front));

        self.right = right * roll_c + up * roll_s;
        self.up = normalize(cross3d(self.right, self.front))
    }
}

impl<F: Float> Camera for PerpectiveCamera<F> {
    type Scalar = F;
    fn view_matrix(&self) -> Matrix4<Self::Scalar> {
        match self.standard {
            UnitVectorStandard::LeftHand => {
                look_at_lh(self.position, self.position + self.front, self.up)
            }
            UnitVectorStandard::RightHand => {
                look_at_rh(self.position, self.position + self.front, self.up)
            }
        }
    }

    fn projection_matrix(&self) -> Matrix4<Self::Scalar> {
        todo!()
    }
}
