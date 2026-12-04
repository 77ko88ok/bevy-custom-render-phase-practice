**euclid > rotation**

# Module: rotation

## Contents

**Structs**

- [`Rotation2D`](#rotation2d) - A transform that can represent rotations in 2d, represented as an angle in radians.
- [`Rotation3D`](#rotation3d) - A transform that can represent rotations in 3d, represented as a quaternion.

---

## euclid::rotation::Rotation2D

*Struct*

A transform that can represent rotations in 2d, represented as an angle in radians.

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `angle: T` - Angle in radians

**Methods:**

- `fn cast_unit<Src2, Dst2>(self: &Self) -> Rotation2D<T, Src2, Dst2>` - Cast the unit, preserving the numeric value.
- `fn to_untyped(self: &Self) -> Rotation2D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(r: &Rotation2D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.
- `fn new(angle: Angle<T>) -> Self` - Creates a rotation from an angle in radians.
- `fn radians(angle: T) -> Self` - Creates a rotation from an angle in radians.
- `fn identity() -> Self` - Creates the identity rotation.
- `fn get_angle(self: &Self) -> Angle<T>` - Returns self.angle as a strongly typed `Angle<T>`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## euclid::rotation::Rotation3D

*Struct*

A transform that can represent rotations in 3d, represented as a quaternion.

Most methods expect the quaternion to be normalized.
When in doubt, use [`unit_quaternion`] instead of [`quaternion`] to create
a rotation as the former will ensure that its result is normalized.

Some people use the `x, y, z, w` (or `w, x, y, z`) notations. The equivalence is
as follows: `x -> i`, `y -> j`, `z -> k`, `w -> r`.
The memory layout of this type corresponds to the `x, y, z, w` notation

[`quaternion`]: Self::quaternion
[`unit_quaternion`]: Self::unit_quaternion

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `i: T` - Component multiplied by the imaginary number `i`.
- `j: T` - Component multiplied by the imaginary number `j`.
- `k: T` - Component multiplied by the imaginary number `k`.
- `r: T` - The real part.

**Methods:**

- `fn quaternion(a: T, b: T, c: T, r: T) -> Self` - Creates a rotation around from a quaternion representation.
- `fn identity() -> Self` - Creates the identity rotation.
- `fn vector_part(self: &Self) -> Vector3D<T, UnknownUnit>` - Returns the vector part (i, j, k) of this quaternion.
- `fn cast_unit<Src2, Dst2>(self: &Self) -> Rotation3D<T, Src2, Dst2>` - Cast the unit, preserving the numeric value.
- `fn to_untyped(self: &Self) -> Rotation3D<T, UnknownUnit, UnknownUnit>` - Drop the units, preserving only the numeric value.
- `fn from_untyped(r: &Rotation3D<T, UnknownUnit, UnknownUnit>) -> Self` - Tag a unitless value with units.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



