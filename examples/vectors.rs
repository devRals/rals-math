use rals_math::prelude::*;

fn main() {
    println!("{}", Matrix::from([[1.0], [2.0], [3.0]]));
    let a = mix(vec2(3.0, 2.0), vec2(1.0, 1.0), 0.3);
    println!("{a:#}");

    PerspectiveCamera::new(1.0, 3.0);
}
