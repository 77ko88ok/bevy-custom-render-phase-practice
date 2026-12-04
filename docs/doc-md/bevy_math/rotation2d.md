**bevy_math > rotation2d**

# Module: rotation2d

## Contents

**Structs**

- [`Rot2`](#rot2) - A 2D rotation.

---

## bevy_math::rotation2d::Rot2

*Struct*

A 2D rotation.

# Example

```
# use approx::assert_relative_eq;
# use bevy_math::{Rot2, Vec2};
use std::f32::consts::PI;

// Create rotations from counterclockwise angles in radians or degrees
let rotation1 = Rot2::radians(PI / 2.0);
let rotation2 = Rot2::degrees(45.0);

// Get the angle back as radians or degrees
assert_eq!(rotation1.as_degrees(), 90.0);
assert_eq!(rotation2.as_radians(), PI / 4.0);

// "Add" rotations together using `*`
#[cfg(feature = "approx")]
assert_relative_eq!(rotation1 * rotation2, Rot2::degrees(135.0));

// Rotate vectors
#[cfg(feature = "approx")]
assert_relative_eq!(rotation1 * Vec2::X, Vec2::Y);
```

**Fields:**
- `cos: f32` - The cosine of the rotation angle.
- `sin: f32` - The sine of the rotation angle.

**Methods:**

- `fn radians(radians: f32) -> Self` - Creates a [`Rot2`] from a counterclockwise angle in radians.
- `fn degrees(degrees: f32) -> Self` - Creates a [`Rot2`] from a counterclockwise angle in degrees.
- `fn turn_fraction(fraction: f32) -> Self` - Creates a [`Rot2`] from a counterclockwise fraction of a full turn of 360 degrees.
- `fn from_sin_cos(sin: f32, cos: f32) -> Self` - Creates a [`Rot2`] from the sine and cosine of an angle.
- `fn as_radians(self: Self) -> f32` - Returns a corresponding rotation angle in radians in the `(-pi, pi]` range.
- `fn as_degrees(self: Self) -> f32` - Returns a corresponding rotation angle in degrees in the `(-180, 180]` range.
- `fn as_turn_fraction(self: Self) -> f32` - Returns a corresponding rotation angle as a fraction of a full 360 degree turn in the `(-0.5, 0.5]` range.
- `fn sin_cos(self: Self) -> (f32, f32)` - Returns the sine and cosine of the rotation angle.
- `fn length(self: Self) -> f32` - Computes the length or norm of the complex number used to represent the rotation.
- `fn length_squared(self: Self) -> f32` - Computes the squared length or norm of the complex number used to represent the rotation.
- `fn length_recip(self: Self) -> f32` - Computes `1.0 / self.length()`.
- `fn try_normalize(self: Self) -> Option<Self>` - Returns `self` with a length of `1.0` if possible, and `None` otherwise.
- `fn normalize(self: Self) -> Self` - Returns `self` with a length of `1.0`.
- `fn fast_renormalize(self: Self) -> Self` - Returns `self` after an approximate normalization, assuming the value is already nearly normalized.
- `fn is_finite(self: Self) -> bool` - Returns `true` if the rotation is neither infinite nor NaN.
- `fn is_nan(self: Self) -> bool` - Returns `true` if the rotation is NaN.
- `fn is_normalized(self: Self) -> bool` - Returns whether `self` has a length of `1.0` or not.
- `fn is_near_identity(self: Self) -> bool` - Returns `true` if the rotation is near [`Rot2::IDENTITY`].
- `fn angle_to(self: Self, other: Self) -> f32` - Returns the angle in radians needed to make `self` and `other` coincide.
- `fn inverse(self: Self) -> Self` - Returns the inverse of the rotation. This is also the conjugate
- `fn nlerp(self: Self, end: Self, s: f32) -> Self` - Performs a linear interpolation between `self` and `rhs` based on
- `fn slerp(self: Self, end: Self, s: f32) -> Self` - Performs a spherical linear interpolation between `self` and `end`

**Traits:** FromRng, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **AbsDiffEq**
  - `fn default_epsilon() -> f32`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: f32) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **From**
  - `fn from(rotation: f32) -> Self` - Creates a [`Rot2`] from a counterclockwise angle in radians.
- **RelativeEq**
  - `fn default_max_relative() -> f32`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: f32, max_relative: f32) -> bool`
- **StableInterpolate**
  - `fn interpolate_stable(self: &Self, other: &Self, t: f32) -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: f32, max_ulps: u32) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Mul**
  - `fn mul(self: Self, rhs: Vec2) -> <Self as >::Output` - Rotates a [`Vec2`] by a [`Rot2`].
- **Mul**
  - `fn mul(self: Self, direction: Dir2) -> <Self as >::Output` - Rotates the [`Dir2`] using a [`Rot2`].
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



