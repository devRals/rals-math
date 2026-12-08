use rals_math::prelude::*;

// --- Construction ---

#[test]
fn initial_fills_every_component() {
    let v = Vector::<i32, 4>::initial(5);

    assert_eq!(v.as_array(), [[5], [5], [5], [5]]);
}

#[test]
fn vector_from_array_preserves_values() {
    let v = Vector::<i32, 3>::from([1, 2, 3]);

    assert_eq!(v.as_array(), [[1], [2], [3]]);
}

// --- Dot product ---

#[test]
fn dot_product_works() {
    let a = Vector::<i32, 3>::from([1, 2, 3]);
    let b = Vector::<i32, 3>::from([4, 5, 6]);

    assert_eq!(a.dot(b), 32);
}

#[test]
fn dot_product_of_orthogonal_vectors_is_zero() {
    let a = Vector::<i32, 3>::from([1, 0, 0]);
    let b = Vector::<i32, 3>::from([0, 1, 0]);

    assert_eq!(a.dot(b), 0);
}

#[test]
fn dot_product_of_zero_vector_is_zero() {
    let a = Vector::<i32, 3>::from([1, 2, 3]);
    let b = Vector::<i32, 3>::zeros();

    assert_eq!(a.dot(b), 0);
}

// --- Magnitude ---

#[test]
fn magnitude_squared_works() {
    let v = Vector::<i32, 3>::from([2, 3, 6]);

    assert_eq!(v.magnitude_squared(), 49);
}

#[test]
fn magnitude_squared_works_for_four_dimensions() {
    let v = Vector::<i32, 4>::from([1, 2, 3, 4]);

    assert_eq!(v.magnitude_squared(), 30);
}

#[test]
fn magnitude_squared_of_zero_vector_is_zero() {
    let v = Vector::<i32, 3>::zeros();

    assert_eq!(v.magnitude_squared(), 0);
}

// --- Floating-point operations ---

fn approx_eq(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 1e-10,
        "expected {a} to be approximately equal to {b}"
    );
}

#[test]
fn magnitude_works() {
    let v = Vector::<f64, 3>::from([2.0, 3.0, 6.0]);

    approx_eq(v.magnitude(), 7.0);
}

#[test]
fn length_is_equal_to_magnitude() {
    let v = Vector::<f64, 3>::from([2.0, 3.0, 6.0]);

    approx_eq(v.length(), v.magnitude());
}

#[test]
fn normalized_vector_has_unit_length() {
    let v = Vector::<f64, 3>::from([3.0, 4.0, 0.0]);

    approx_eq(v.normalized().magnitude(), 1.0);
}

#[test]
fn normalized_vector_preserves_direction() {
    let v = Vector::<f64, 3>::from([3.0, 4.0, 0.0]);
    let normalized = v.normalized();

    approx_eq(normalized[0], 0.6);
    approx_eq(normalized[1], 0.8);
    approx_eq(normalized[2], 0.0);
}

#[test]
fn distance_between_vectors_works() {
    let a = Vector::<f64, 3>::from([1.0, 2.0, 3.0]);
    let b = Vector::<f64, 3>::from([4.0, 6.0, 3.0]);

    approx_eq(a.distance(b), 5.0);
}

#[test]
fn distance_includes_every_dimension() {
    let a = Vector::<f64, 3>::from([0.0, 0.0, 0.0]);
    let b = Vector::<f64, 3>::from([0.0, 0.0, 5.0]);

    approx_eq(a.distance(b), 5.0);
}

#[test]
fn distance_from_vector_to_itself_is_zero() {
    let v = Vector::<f64, 3>::from([1.0, 2.0, 3.0]);

    approx_eq(v.distance(v), 0.0);
}
