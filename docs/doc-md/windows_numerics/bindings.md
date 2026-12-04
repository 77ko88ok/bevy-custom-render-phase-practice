**windows_numerics > bindings**

# Module: bindings

## Contents

**Structs**

- [`Matrix3x2`](#matrix3x2)
- [`Matrix4x4`](#matrix4x4)
- [`Vector2`](#vector2)
- [`Vector3`](#vector3)
- [`Vector4`](#vector4)

---

## windows_numerics::bindings::Matrix3x2

*Struct*

**Fields:**
- `M11: f32`
- `M12: f32`
- `M21: f32`
- `M22: f32`
- `M31: f32`
- `M32: f32`

**Methods:**

- `fn identity() -> Self`
- `fn translation(x: f32, y: f32) -> Self`
- `fn rotation(angle: f32) -> Self`
- `fn rotation_around(angle: f32, center: Vector2) -> Self`
- `fn scale(scale_x: f32, scale_y: f32) -> Self`
- `fn scale_around(scale_x: f32, scale_y: f32, center: Vector2) -> Self`
- `fn skew(angle_x: f32, angle_y: f32) -> Self`
- `fn skew_around(angle_x: f32, angle_y: f32, center: Vector2) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`



## windows_numerics::bindings::Matrix4x4

*Struct*

**Fields:**
- `M11: f32`
- `M12: f32`
- `M13: f32`
- `M14: f32`
- `M21: f32`
- `M22: f32`
- `M23: f32`
- `M24: f32`
- `M31: f32`
- `M32: f32`
- `M33: f32`
- `M34: f32`
- `M41: f32`
- `M42: f32`
- `M43: f32`
- `M44: f32`

**Methods:**

- `fn translation(x: f32, y: f32, z: f32) -> Self`
- `fn rotation_y(degree: f32) -> Self`
- `fn perspective_projection(depth: f32) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **Default**
  - `fn default() -> Self`



## windows_numerics::bindings::Vector2

*Struct*

**Fields:**
- `X: f32`
- `Y: f32`

**Methods:**

- `fn new(X: f32, Y: f32) -> Self`
- `fn zero() -> Self`
- `fn one() -> Self`
- `fn unit_x() -> Self`
- `fn unit_y() -> Self`
- `fn dot(self: &Self, rhs: &Self) -> f32`
- `fn length_squared(self: &Self) -> f32`
- `fn length(self: &Self) -> f32`
- `fn distance(self: &Self, value: &Self) -> f32`
- `fn distance_squared(self: &Self, value: &Self) -> f32`
- `fn normalize(self: &Self) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> Self`



## windows_numerics::bindings::Vector3

*Struct*

**Fields:**
- `X: f32`
- `Y: f32`
- `Z: f32`

**Methods:**

- `fn new(X: f32, Y: f32, Z: f32) -> Self`
- `fn zero() -> Self`
- `fn one() -> Self`
- `fn unit_x() -> Self`
- `fn unit_y() -> Self`
- `fn unit_z() -> Self`
- `fn dot(self: &Self, rhs: &Self) -> f32`
- `fn length_squared(self: &Self) -> f32`
- `fn length(self: &Self) -> f32`
- `fn distance(self: &Self, value: &Self) -> f32`
- `fn distance_squared(self: &Self, value: &Self) -> f32`
- `fn normalize(self: &Self) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **Div**
  - `fn div(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`



## windows_numerics::bindings::Vector4

*Struct*

**Fields:**
- `X: f32`
- `Y: f32`
- `Z: f32`
- `W: f32`

**Methods:**

- `fn new(X: f32, Y: f32, Z: f32, W: f32) -> Self`
- `fn zero() -> Self`
- `fn one() -> Self`
- `fn unit_x() -> Self`
- `fn unit_y() -> Self`
- `fn unit_z() -> Self`
- `fn unit_w() -> Self`
- `fn dot(self: &Self, rhs: &Self) -> f32`
- `fn length_squared(self: &Self) -> f32`
- `fn length(self: &Self) -> f32`
- `fn distance(self: &Self, value: &Self) -> f32`
- `fn distance_squared(self: &Self, value: &Self) -> f32`
- `fn normalize(self: &Self) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: &Self) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> Self`
- **Div**
  - `fn div(self: Self, rhs: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: Self) -> Self`



