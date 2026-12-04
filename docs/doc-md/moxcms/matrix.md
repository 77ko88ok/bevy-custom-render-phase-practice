**moxcms > matrix**

# Module: matrix

## Contents

**Structs**

- [`Matrix3`](#matrix3)
- [`Matrix3d`](#matrix3d) - Matrix math helper
- [`Matrix3f`](#matrix3f) - Matrix math helper
- [`Matrix4f`](#matrix4f)
- [`Vector3`](#vector3) - Vector math helper
- [`Vector4`](#vector4) - Vector math helper
- [`Xyz`](#xyz) - Holds CIE XYZ representation
- [`Xyzd`](#xyzd) - Holds CIE XYZ representation, in double precision

**Constants**

- [`BT2020_MATRIX`](#bt2020_matrix)
- [`DISPLAY_P3_MATRIX`](#display_p3_matrix)
- [`SRGB_MATRIX`](#srgb_matrix)

**Type Aliases**

- [`Vector3d`](#vector3d)
- [`Vector3f`](#vector3f)
- [`Vector3i`](#vector3i)
- [`Vector3u`](#vector3u)
- [`Vector4d`](#vector4d)
- [`Vector4f`](#vector4f)
- [`Vector4i`](#vector4i)

---

## moxcms::matrix::BT2020_MATRIX

*Constant*: `Matrix3d`



## moxcms::matrix::DISPLAY_P3_MATRIX

*Constant*: `Matrix3d`



## moxcms::matrix::Matrix3

*Struct*

**Generic Parameters:**
- T

**Fields:**
- `v: [[T; 3]; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## moxcms::matrix::Matrix3d

*Struct*

Matrix math helper

**Fields:**
- `v: [[f64; 3]; 3]`

**Methods:**

- `fn transpose(self: &Self) -> Matrix3d`
- `fn test_equality(self: &Self, other: Matrix3d) -> bool`
- `fn determinant(self: &Self) -> Option<f64>`
- `fn inverse(self: &Self) -> Self`
- `fn mul_row<const R>(self: &Self, rhs: f64) -> Self`
- `fn mul_row_vector<const R>(self: &Self, rhs: Vector3d) -> Self`
- `fn mul_vector(self: &Self, other: Vector3d) -> Vector3d`
- `fn mat_mul(self: &Self, other: Matrix3d) -> Self`
- `fn mat_mul_const(self: &Self, other: Matrix3d) -> Self`
- `fn to_f32(self: &Self) -> Matrix3f`

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Matrix3d) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::matrix::Matrix3f

*Struct*

Matrix math helper

**Fields:**
- `v: [[f32; 3]; 3]`

**Methods:**

- `fn transpose(self: &Self) -> Matrix3f`
- `fn test_equality(self: &Self, other: Matrix3f) -> bool`
- `fn determinant(self: &Self) -> Option<f32>`
- `fn inverse(self: &Self) -> Self`
- `fn mul_row<const R>(self: &Self, rhs: f32) -> Self`
- `fn mul_row_vector<const R>(self: &Self, rhs: Vector3f) -> Self`
- `fn mul_vector(self: &Self, other: Vector3f) -> Vector3f`
- `fn f_mul_vector(self: &Self, other: Vector3f) -> Vector3f` - Multiply using FMA
- `fn mat_mul(self: &Self, other: Matrix3f) -> Self`
- `fn mat_mul_const(self: &Self, other: Matrix3f) -> Self`
- `fn to_f64(self: &Self) -> Matrix3d`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Matrix3f) -> <Self as >::Output`



## moxcms::matrix::Matrix4f

*Struct*

**Fields:**
- `v: [[f32; 4]; 4]`

**Methods:**

- `fn determinant(self: &Self) -> Option<f32>`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::matrix::SRGB_MATRIX

*Constant*: `Matrix3d`



## moxcms::matrix::Vector3

*Struct*

Vector math helper

**Generic Parameters:**
- T

**Fields:**
- `v: [T; 3]`

**Methods:**

- `fn cast<V>(self: &Self) -> Vector3<V>`
- `fn to_<Z>(self: Self) -> Vector3<Z>`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: Vector3<T>) -> <Self as >::Output`
- **Shr**
  - `fn shr(self: Self, rhs: i32) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: T) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: T) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: Vector3<T>) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Vector3<T>) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: T) -> Self`



## moxcms::matrix::Vector3d

*Type Alias*: `Vector3<f64>`



## moxcms::matrix::Vector3f

*Type Alias*: `Vector3<f32>`



## moxcms::matrix::Vector3i

*Type Alias*: `Vector3<i32>`



## moxcms::matrix::Vector3u

*Type Alias*: `Vector3<u32>`



## moxcms::matrix::Vector4

*Struct*

Vector math helper

**Generic Parameters:**
- T

**Fields:**
- `v: [T; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: T) -> Self`
- **Shr**
  - `fn shr(self: Self, rhs: i32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: Vector4<T>) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Vector4<T>) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: T) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: T) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: Vector4<T>) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::matrix::Vector4d

*Type Alias*: `Vector4<f64>`



## moxcms::matrix::Vector4f

*Type Alias*: `Vector4<f32>`



## moxcms::matrix::Vector4i

*Type Alias*: `Vector4<i32>`



## moxcms::matrix::Xyz

*Struct*

Holds CIE XYZ representation

**Fields:**
- `x: f32`
- `y: f32`
- `z: f32`

**Methods:**

- `fn to_xyy(self: &Self) -> [f32; 3]`
- `fn from_xyy(xyy: [f32; 3]) -> Xyz`
- `fn new(x: f32, y: f32, z: f32) -> Self`
- `fn to_vector(self: Self) -> Vector3f`
- `fn to_vector_d(self: Self) -> Vector3d`
- `fn matrix_mul(self: &Self, matrix: Matrix3f) -> Self`
- `fn from_linear_rgb(rgb: crate::Rgb<f32>, rgb_to_xyz: Matrix3f) -> Self`
- `fn normalize(self: Self) -> Self`
- `fn to_linear_rgb(self: Self, rgb_to_xyz: Matrix3f) -> crate::Rgb<f32>`
- `fn to_xyzd(self: Self) -> Xyzd`

**Traits:** Copy

**Trait Implementations:**

- **Div**
  - `fn div(self: Self, rhs: Xyz) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Matrix3f) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Xyz) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`



## moxcms::matrix::Xyzd

*Struct*

Holds CIE XYZ representation, in double precision

**Fields:**
- `x: f64`
- `y: f64`
- `z: f64`

**Methods:**

- `fn new(x: f64, y: f64, z: f64) -> Self`
- `fn to_vector(self: Self) -> Vector3f`
- `fn to_vector_d(self: Self) -> Vector3d`
- `fn matrix_mul(self: &Self, matrix: Matrix3d) -> Self`
- `fn from_linear_rgb(rgb: crate::Rgb<f64>, rgb_to_xyz: Matrix3d) -> Self`
- `fn normalize(self: Self) -> Self`
- `fn to_linear_rgb(self: Self, rgb_to_xyz: Matrix3d) -> crate::Rgb<f64>`
- `fn to_xyz(self: Self) -> Xyz`
- `fn to_xyzd(self: Self) -> Xyzd`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: f64) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Xyzd) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **Div**
  - `fn div(self: Self, rhs: Xyzd) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Matrix3d) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, rhs: f64) -> <Self as >::Output`



