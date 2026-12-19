# rals_math

A small, generic linear algebra library for graphics and game programming, written in Rust.

`rals_math` gives you const-generic matrices and vectors, the usual shader-style helper functions (`mix`, `clamp`, `smoothstep`, ...), 3D transforms, and a ready-to-use perspective camera. It works with any numeric type that implements the library's `Number` trait, and it can run in `no_std` environments.

## Features

| Feature     | What it does                                                                 |
| ----------- | ---------------------------------------------------------------------------- |
| `std`       | Uses the standard library. Enables float math (`sqrt`, `sin`, `cos`, ...).   |
| `libm`      | Uses `libm` for float math instead. This is the `no_std` friendly option.    |
| `transform` | Enables `Transform`, `Transformation` and the 4x4 transform matrix builders. |
| `quaternion` | Enables the `Quaternion` struct `Transformation` and let camera use it instead of using the `EulerRotations` struct. |
| `cam`       | Enables `PerspectiveCamera`, `look_at_*` and `perspective_*` functions.      |

Things to keep in mind:

- `std` and `libm` **cannot** be enabled together (compile error).
- `transform` and `cam` need either `std` or `libm`, because they rely on float math.
- Without `std`, the crate is `#![no_std]`. Without `std` or `libm`, only integer-friendly functionality is available (no `magnitude`, `normalized`, `floor`, ...).
- If `quaternion` and `cam` feature enabled, camera structs (`PerspectiveCamera`, `OrthographicCamera` etc.) will start using the `Quaternion` struct for rotations of the camera instead of relying on the `EulerRotations` struct

## Core ideas

**Matrices** are `Matrix<T, R, C>`: a `R x C` grid of numbers stored in **row-major** order inside a `[[T; C]; R]` array. `SquareMatrix<T, S>` and aliases like `Matrix4<T>` cover the common cases.

**Vectors** are just `S x 1` matrices (`Vector<T, S>`), so they are **column vectors**. Aliases `Vector2`, `Vector3` and `Vector4` are provided, along with the `vec2`, `vec3`, `vec4` helper functions.

**Conventions worth knowing:**

- `m[(row, col)]` and `m[i]` are **0-indexed**.
- `nth_row`, `nth_column`, `nth_column_copied` are **1-indexed** (the 1st row is `nth_row(1)`).
- Transform matrices put translation in the **last column**, so you transform a point with `matrix * vector`.
- Matrix multiplication follows the usual math rule: `(M x N) * (N x P) = (M x P)`.

## Quick tour

```rust
use rals_math::prelude::*;

// Vectors
let a = Vector3::new(1.0f32, 2.0, 3.0);
let b = Vector3::new(4.0, 5.0, 6.0);
let d = a.dot(b);              // 32.0
let n = a.normalized_or_zero(); // safe normalization, never NaN
let c = cross3d([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);

// Matrices
let m = Matrix::from_array([
    [1.0, 2.0],
    [3.0, 4.0],
]);
let det = m.determinant();     // -2.0
let inv = m.inverse();         // Option<Matrix>, None if singular
let t = m.transpose();

// Shader-style helpers
let x = mix(0.0, 10.0, 0.25);  // 2.5
let y = clamp(15, 0, 10);      // 10
```

### Transforms (`transform` feature)

`Transform` stores a translation, a rotation (as an axis-angle vector, where the direction is the axis and the length is the angle in radians), and a scale. `model_matrix()` combines them as `Translation * Rotation * Scale`.

```rust
use rals_math::prelude::*;
use rals_math::transform::*;

let mut t = Transform::<f32>::default();
t.translate(Vector3::new(0.0, 1.0, 0.0));
t.rotate(core::f32::consts::FRAC_PI_2, Vector3::Y);
t.scale(Vector3::new(2.0, 2.0, 2.0));

let model = t.model_matrix();
```

Note that `translate`, `rotate` and `scale` on `Transform` **set** the value, they do not accumulate.

### Camera (`cam` feature)

`PerspectiveCamera` supports left-handed and right-handed conventions and both `[-1, 1]` (OpenGL style) and `[0, 1]` (Vulkan / D3D / wgpu style) depth ranges.

```rust
use rals_math::prelude::*;

let mut cam = PerspectiveCamera::new(
    core::f32::consts::FRAC_PI_2, // vertical field of view in radians
    800.0 / 600.0,                // aspect ratio
    Handedness::RightHand,
    DepthRange::NegOneToOne,
);

cam.move_forward(2.0);
cam.set_yaw += 0.1;
cam.update_camera(); // recompute front/right/up after changing position or rotation

let view = cam.view_matrix();
let proj = cam.projection_matrix();
```

Call `update_camera()` after changing `rotations`, otherwise the movement helpers and the view matrix keep using the old direction vectors.

## Module overview

- `matrices`: `Matrix` and `SquareMatrix` types, operators, determinant, inverse, transpose.
- `vectors`: `Vector` type and its methods (dot, magnitude, normalization, swizzle-like getters).
- root functions: `abs`, `min`, `max`, `clamp`, `mix`, `sign`, `saturate`, `step`, `smoothstep`, `floor`, `ceil`, `round`, `degrees`, `radians`, `dot`, `cross2d`, `cross3d`, constructors like `vec3` / `mat4`.
- `transform` (feature): `Transform` and the `Transformation` trait.
- `camera` (feature): `Camera` trait, `PerspectiveCamera`, `Handedness`, `DepthRange`, `EulerRotations`.
- `prelude`: re-exports the commonly used items. Import it with `use rals_math::prelude::*;`.
