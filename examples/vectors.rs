use rals_math::camera::*;
use rals_math::prelude::*;
use rals_math::quaternion::Quaternion;

fn main() {
    println!("{}", Matrix::from([[1.0], [2.0], [3.0]]));
    let a = mix(vec2(3.0, 2.0), vec2(1.0, 1.0), 0.3);
    println!("{a:#}");

    let q = Quaternion::<f32>::IDENTITY;
    q.normalized();

    PerspectiveCamera::new(1.0, 3.0, 0.1, 500.0);
}
