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

// --- Transposition ---

#[test]
fn transpose_of_square_matrix_works() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m.transpose().as_array(), [[1, 3], [2, 4]]);
}

#[test]
fn transpose_of_rectangular_matrix_swaps_dimensions() {
    let m = Matrix::<i32, 2, 3>::from_array([[1, 2, 3], [4, 5, 6]]);

    let transposed: Matrix<i32, 3, 2> = m.transpose();

    assert_eq!(transposed.as_array(), [[1, 4], [2, 5], [3, 6]]);
}

#[test]
fn transposing_twice_returns_original_matrix() {
    let m = Matrix::<i32, 2, 3>::from_array([[1, 2, 3], [4, 5, 6]]);

    assert_eq!(m.transpose().transpose(), m);
}

// --- Matrix invariants ---

#[test]
fn identity_on_left_preserves_matrix() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    assert_eq!((Matrix::identity() * m).as_array(), m.as_array());
}

#[test]
fn multiplication_by_zero_returns_zero_matrix() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    assert_eq!((m * Matrix::zeros()).as_array(), [[0, 0], [0, 0]]);
}

#[test]
fn multiplying_rectangular_matrix_by_identity_preserves_it() {
    let m = Matrix::<i32, 2, 3>::from_array([[1, 2, 3], [4, 5, 6]]);

    let result = m * Matrix::<i32, 3, 3>::identity();

    assert_eq!(result, m);
}

#[test]
fn addition_with_zero_preserves_matrix() {
    let m = Matrix::<i32, 2, 3>::from_array([[1, 2, 3], [4, 5, 6]]);

    assert_eq!(m + Matrix::zeros(), m);
}

#[test]
fn subtraction_of_matrix_from_itself_returns_zero() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m - m, Matrix::zeros());
}

#[test]
fn multiplication_by_one_preserves_matrix() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m * 1, m);
}

#[test]
fn multiplication_by_zero_returns_zero() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m * 0, Matrix::zeros());
}

// --- More matrix multiplication cases ---

#[test]
fn matrix_multiplication_with_single_row() {
    let a = Matrix::<i32, 1, 3>::from_array([[1, 2, 3]]);
    let b = Matrix::<i32, 3, 1>::from_array([[4], [5], [6]]);

    let result = a * b;

    assert_eq!(result.as_array(), [[32]]);
}

#[test]
fn matrix_multiplication_with_single_column() {
    let a = Matrix::<i32, 3, 1>::from_array([[2], [3], [4]]);
    let b = Matrix::<i32, 1, 2>::from_array([[5, 6]]);

    let result = a * b;

    assert_eq!(result.as_array(), [[10, 12], [15, 18], [20, 24]]);
}

#[test]
fn matrix_multiplication_is_not_commutative() {
    let a = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    let b = Matrix::<i32, 2, 2>::from_array([[5, 6], [7, 8]]);

    assert_ne!(a * b, b * a);
}

// --- Determinant properties ---

#[test]
fn determinant_of_triangular_matrix_is_product_of_diagonal() {
    let m = Matrix::<i32, 3, 3>::from_array([[2, 3, 4], [0, 5, 6], [0, 0, 7]]);

    assert_eq!(m.determinant(), 70);
}

#[test]
fn determinant_of_diagonal_matrix_is_product_of_diagonal() {
    let m = Matrix::<i32, 3, 3>::from_array([[2, 0, 0], [0, 3, 0], [0, 0, 4]]);

    assert_eq!(m.determinant(), 24);
}

#[test]
fn determinant_of_transposed_matrix_is_unchanged() {
    let m = Matrix::<i32, 3, 3>::from_array([[1, 2, 3], [4, 5, 6], [7, 8, 10]]);

    assert_eq!(m.determinant(), m.transpose().determinant());
}

#[test]
fn determinant_of_matrix_with_swapped_rows_changes_sign() {
    let m = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    let swapped = Matrix::<i32, 2, 2>::from_array([[3, 4], [1, 2]]);

    assert_eq!(swapped.determinant(), -m.determinant());
}

#[test]
fn determinant_of_diagonal_identity_scaled_matrix() {
    let m = Matrix::<i32, 3, 3>::from_array([[2, 0, 0], [0, 2, 0], [0, 0, 2]]);

    assert_eq!(m.determinant(), 8);
}

// --- Trace properties ---

#[test]
fn trace_of_transposed_matrix_is_unchanged() {
    let m = Matrix::<i32, 3, 3>::from_array([[1, 2, 3], [4, 5, 6], [7, 8, 9]]);

    assert_eq!(m.trace(), m.transpose().trace());
}

#[test]
fn trace_is_linear_under_addition() {
    let a = Matrix::<i32, 2, 2>::from_array([[1, 2], [3, 4]]);

    let b = Matrix::<i32, 2, 2>::from_array([[5, 6], [7, 8]]);

    assert_eq!((a + b).trace(), a.trace() + b.trace());
}
