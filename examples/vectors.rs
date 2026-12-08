use core::f64;

use rals_math::prelude::*;

fn main() {
    let vector = vec4(2.0, 3.0, 1.0, 1.0);
    println!("vector: {vector}");

    let t = Transform::new(
        vec3(2.0, 3.0, 5.0),
        vec3(0.0, f64::consts::PI * 2.0, 0.0),
        vec3(1.0, 1.0, 2.0),
    );

    let mat1 = t.model_matrix();
    let mat2 = Matrix::new_translation(t.translation)
        * Matrix::new_rotation_z(t.rotation[2])
        * Matrix::new_rotation_y(t.rotation[1])
        * Matrix::new_rotation_x(t.rotation[0])
        * Matrix::new_scaling(t.scale);

    println!("mat1: {mat1}");
    println!("mat2: {mat2}");
    println!("mat1 transform: {}", mat1 * vector);
    println!("mat2 transform: {}", mat1 * vector);

    assert_eq!(mat1, mat2);
}
