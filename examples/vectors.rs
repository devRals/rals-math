use rals_math::prelude::*;

fn main() {
    let t = Transform::default();
    let model_mat = t.model_matrix();
    let vec = Vector::from([1.0, 2.0, 3.0, 1.0]);
    let transformed_vector = model_mat * vec;

    println!(
        "Regular Vector:{vec}\nTransformed vector:\n{transformed_vector}\nTransform Matrix:\n{model_mat}"
    );
}
