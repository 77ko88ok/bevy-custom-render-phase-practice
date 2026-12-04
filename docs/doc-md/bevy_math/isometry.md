**bevy_math > isometry**

# Module: isometry

## Contents

**Structs**

- [`Isometry2d`](#isometry2d) - An isometry in two dimensions, representing a rotation followed by a translation.
- [`Isometry3d`](#isometry3d) - An isometry in three dimensions, representing a rotation followed by a translation.

---

## bevy_math::isometry::Isometry2d

*Struct*

An isometry in two dimensions, representing a rotation followed by a translation.
This can often be useful for expressing relative positions and transformations from one position to another.

In particular, this type represents a distance-preserving transformation known as a *rigid motion* or a *direct motion*,
and belongs to the special [Euclidean group] SE(2). This includes translation and rotation, but excludes reflection.

For the three-dimensional version, see [`Isometry3d`].

[Euclidean group]: https://en.wikipedia.org/wiki/Euclidean_group

# Example

Isometries can be created from a given translation and rotation:

```
# use bevy_math::{Isometry2d, Rot2, Vec2};
#
let iso = Isometry2d::new(Vec2::new(2.0, 1.0), Rot2::degrees(90.0));
```

Or from separate parts:

```
# use bevy_math::{Isometry2d, Rot2, Vec2};
#
let iso1 = Isometry2d::from_translation(Vec2::new(2.0, 1.0));
let iso2 = Isometry2d::from_rotation(Rot2::degrees(90.0));
```

The isometries can be used to transform points:

```
# use approx::assert_abs_diff_eq;
# use bevy_math::{Isometry2d, Rot2, Vec2};
#
let iso = Isometry2d::new(Vec2::new(2.0, 1.0), Rot2::degrees(90.0));
let point = Vec2::new(4.0, 4.0);

// These are equivalent
let result = iso.transform_point(point);
let result = iso * point;

assert_eq!(result, Vec2::new(-2.0, 5.0));
```

Isometries can also be composed together:

```
# use bevy_math::{Isometry2d, Rot2, Vec2};
#
# let iso = Isometry2d::new(Vec2::new(2.0, 1.0), Rot2::degrees(90.0));
# let iso1 = Isometry2d::from_translation(Vec2::new(2.0, 1.0));
# let iso2 = Isometry2d::from_rotation(Rot2::degrees(90.0));
#
assert_eq!(iso1 * iso2, iso);
```

One common operation is to compute an isometry representing the relative positions of two objects
for things like intersection tests. This can be done with an inverse transformation:

```
# use bevy_math::{Isometry2d, Rot2, Vec2};
#
let circle_iso = Isometry2d::from_translation(Vec2::new(2.0, 1.0));
let rectangle_iso = Isometry2d::from_rotation(Rot2::degrees(90.0));

// Compute the relative position and orientation between the two shapes
let relative_iso = circle_iso.inverse() * rectangle_iso;

// Or alternatively, to skip an extra rotation operation:
let relative_iso = circle_iso.inverse_mul(rectangle_iso);
```

**Fields:**
- `rotation: crate::Rot2` - The rotational part of a two-dimensional isometry.
- `translation: crate::Vec2` - The translational part of a two-dimensional isometry.

**Methods:**

- `fn new(translation: Vec2, rotation: Rot2) -> Self` - Create a two-dimensional isometry from a rotation and a translation.
- `fn from_rotation(rotation: Rot2) -> Self` - Create a two-dimensional isometry from a rotation.
- `fn from_translation(translation: Vec2) -> Self` - Create a two-dimensional isometry from a translation.
- `fn from_xy(x: f32, y: f32) -> Self` - Create a two-dimensional isometry from a translation with the given `x` and `y` components.
- `fn inverse(self: &Self) -> Self` - The inverse isometry that undoes this one.
- `fn inverse_mul(self: &Self, rhs: Self) -> Self` - Compute `iso1.inverse() * iso2` in a more efficient way for one-shot cases.
- `fn transform_point(self: &Self, point: Vec2) -> Vec2` - Transform a point by rotating and translating it using this isometry.
- `fn inverse_transform_point(self: &Self, point: Vec2) -> Vec2` - Transform a point by rotating and translating it using the inverse of this isometry.

**Traits:** Copy

**Trait Implementations:**

- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **From**
  - `fn from(rotation: Rot2) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Dir2) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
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
- **Mul**
  - `fn mul(self: Self, rhs: Vec2) -> <Self as >::Output`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **From**
  - `fn from(translation: Vec2) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_math::isometry::Isometry3d

*Struct*

An isometry in three dimensions, representing a rotation followed by a translation.
This can often be useful for expressing relative positions and transformations from one position to another.

In particular, this type represents a distance-preserving transformation known as a *rigid motion* or a *direct motion*,
and belongs to the special [Euclidean group] SE(3). This includes translation and rotation, but excludes reflection.

For the two-dimensional version, see [`Isometry2d`].

[Euclidean group]: https://en.wikipedia.org/wiki/Euclidean_group

# Example

Isometries can be created from a given translation and rotation:

```
# use bevy_math::{Isometry3d, Quat, Vec3};
# use std::f32::consts::FRAC_PI_2;
#
let iso = Isometry3d::new(Vec3::new(2.0, 1.0, 3.0), Quat::from_rotation_z(FRAC_PI_2));
```

Or from separate parts:

```
# use bevy_math::{Isometry3d, Quat, Vec3};
# use std::f32::consts::FRAC_PI_2;
#
let iso1 = Isometry3d::from_translation(Vec3::new(2.0, 1.0, 3.0));
let iso2 = Isometry3d::from_rotation(Quat::from_rotation_z(FRAC_PI_2));
```

The isometries can be used to transform points:

```
# use approx::assert_relative_eq;
# use bevy_math::{Isometry3d, Quat, Vec3};
# use std::f32::consts::FRAC_PI_2;
#
let iso = Isometry3d::new(Vec3::new(2.0, 1.0, 3.0), Quat::from_rotation_z(FRAC_PI_2));
let point = Vec3::new(4.0, 4.0, 4.0);

// These are equivalent
let result = iso.transform_point(point);
let result = iso * point;

assert_relative_eq!(result, Vec3::new(-2.0, 5.0, 7.0));
```

Isometries can also be composed together:

```
# use bevy_math::{Isometry3d, Quat, Vec3};
# use std::f32::consts::FRAC_PI_2;
#
# let iso = Isometry3d::new(Vec3::new(2.0, 1.0, 3.0), Quat::from_rotation_z(FRAC_PI_2));
# let iso1 = Isometry3d::from_translation(Vec3::new(2.0, 1.0, 3.0));
# let iso2 = Isometry3d::from_rotation(Quat::from_rotation_z(FRAC_PI_2));
#
assert_eq!(iso1 * iso2, iso);
```

One common operation is to compute an isometry representing the relative positions of two objects
for things like intersection tests. This can be done with an inverse transformation:

```
# use bevy_math::{Isometry3d, Quat, Vec3};
# use std::f32::consts::FRAC_PI_2;
#
let sphere_iso = Isometry3d::from_translation(Vec3::new(2.0, 1.0, 3.0));
let cuboid_iso = Isometry3d::from_rotation(Quat::from_rotation_z(FRAC_PI_2));

// Compute the relative position and orientation between the two shapes
let relative_iso = sphere_iso.inverse() * cuboid_iso;

// Or alternatively, to skip an extra rotation operation:
let relative_iso = sphere_iso.inverse_mul(cuboid_iso);
```

**Fields:**
- `rotation: crate::Quat` - The rotational part of a three-dimensional isometry.
- `translation: crate::Vec3A` - The translational part of a three-dimensional isometry.

**Methods:**

- `fn new<impl Into<Vec3A>>(translation: impl Trait, rotation: Quat) -> Self` - Create a three-dimensional isometry from a rotation and a translation.
- `fn from_rotation(rotation: Quat) -> Self` - Create a three-dimensional isometry from a rotation.
- `fn from_translation<impl Into<Vec3A>>(translation: impl Trait) -> Self` - Create a three-dimensional isometry from a translation.
- `fn from_xyz(x: f32, y: f32, z: f32) -> Self` - Create a three-dimensional isometry from a translation with the given `x`, `y`, and `z` components.
- `fn inverse(self: &Self) -> Self` - The inverse isometry that undoes this one.
- `fn inverse_mul(self: &Self, rhs: Self) -> Self` - Compute `iso1.inverse() * iso2` in a more efficient way for one-shot cases.
- `fn transform_point<impl Into<Vec3A>>(self: &Self, point: impl Trait) -> Vec3A` - Transform a point by rotating and translating it using this isometry.
- `fn inverse_transform_point<impl Into<Vec3A>>(self: &Self, point: impl Trait) -> Vec3A` - Transform a point by rotating and translating it using the inverse of this isometry.

**Traits:** Copy

**Trait Implementations:**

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
- **AbsDiffEq**
  - `fn default_epsilon() -> <Self as >::Epsilon`
  - `fn abs_diff_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **RelativeEq**
  - `fn default_max_relative() -> <Self as >::Epsilon`
  - `fn relative_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_relative: <Self as >::Epsilon) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(rotation: Quat) -> Self`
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
- **UlpsEq**
  - `fn default_max_ulps() -> u32`
  - `fn ulps_eq(self: &Self, other: &Self, epsilon: <Self as >::Epsilon, max_ulps: u32) -> bool`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Vec3A) -> <Self as >::Output`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **From**
  - `fn from(translation: Vec3A) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Vec3) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **From**
  - `fn from(translation: Vec3) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Dir3) -> <Self as >::Output`



