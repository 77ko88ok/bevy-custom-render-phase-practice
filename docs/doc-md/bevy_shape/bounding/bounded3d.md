**bevy_shape > bounding > bounded3d**

# Module: bounding::bounded3d

## Contents

**Structs**

- [`Aabb3d`](#aabb3d) - A 3D axis-aligned bounding box
- [`BoundingSphere`](#boundingsphere) - A bounding sphere

**Traits**

- [`Bounded3d`](#bounded3d) - A trait with methods that return 3D bounding volumes for a shape.

---

## bevy_shape::bounding::bounded3d::Aabb3d

*Struct*

A 3D axis-aligned bounding box

**Fields:**
- `min: bevy_math::Vec3A` - The minimum point of the box
- `max: bevy_math::Vec3A` - The maximum point of the box

**Methods:**

- `fn new<impl Into<Vec3A>, impl Into<Vec3A>>(center: impl Trait, half_size: impl Trait) -> Self` - Constructs an AABB from its center and half-size.
- `fn from_min_max<impl Into<Vec3A>, impl Into<Vec3A>>(min: impl Trait, max: impl Trait) -> Self` - Constructs an AABB from its minimum and maximum extent.
- `fn from_point_cloud<impl Into<Isometry3d>, impl Into<Vec3A>, impl Iterator<Item = impl Into<Vec3A>>>(isometry: impl Trait, points: impl Trait) -> Aabb3d` - Computes the smallest [`Aabb3d`] containing the given set of points,
- `fn bounding_sphere(self: &Self) -> BoundingSphere` - Computes the smallest [`BoundingSphere`] containing this [`Aabb3d`].
- `fn closest_point<impl Into<Vec3A>>(self: &Self, point: impl Trait) -> Vec3A` - Finds the point on the AABB that is closest to the given `point`.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **IntersectsVolume**
  - `fn intersects(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **From**
  - `fn from(value: Cuboid) -> Self`
- **IntersectsVolume**
  - `fn intersects(self: &Self, sphere: &BoundingSphere) -> bool`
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
- **BoundingVolume**
  - `fn center(self: &Self) -> <Self as >::Translation`
  - `fn half_size(self: &Self) -> <Self as >::HalfSize`
  - `fn visible_area(self: &Self) -> f32`
  - `fn contains(self: &Self, other: &Self) -> bool`
  - `fn merge(self: &Self, other: &Self) -> Self`
  - `fn grow<impl Into<Self::HalfSize>>(self: &Self, amount: impl Trait) -> Self`
  - `fn shrink<impl Into<Self::HalfSize>>(self: &Self, amount: impl Trait) -> Self`
  - `fn scale_around_center<impl Into<Self::HalfSize>>(self: &Self, scale: impl Trait) -> Self`
  - `fn transformed_by<impl Into<Self::Translation>, impl Into<Self::Rotation>>(self: Self, translation: impl Trait, rotation: impl Trait) -> Self` - Transforms the bounding volume by first rotating it around the origin and then applying a translation.
  - `fn transform_by<impl Into<Self::Translation>, impl Into<Self::Rotation>>(self: & mut Self, translation: impl Trait, rotation: impl Trait)` - Transforms the bounding volume by first rotating it around the origin and then applying a translation.
  - `fn translate_by<impl Into<Self::Translation>>(self: & mut Self, translation: impl Trait)`
  - `fn rotated_by<impl Into<Self::Rotation>>(self: Self, rotation: impl Trait) -> Self` - Rotates the bounding volume around the origin by the given rotation.
  - `fn rotate_by<impl Into<Self::Rotation>>(self: & mut Self, rotation: impl Trait)` - Rotates the bounding volume around the origin by the given rotation.
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_shape::bounding::bounded3d::Bounded3d

*Trait*

A trait with methods that return 3D bounding volumes for a shape.

**Methods:**

- `aabb_3d`: Get an axis-aligned bounding box for the shape translated and rotated by the given isometry.
- `bounding_sphere`: Get a bounding sphere for the shape translated and rotated by the given isometry.



## bevy_shape::bounding::bounded3d::BoundingSphere

*Struct*

A bounding sphere

**Fields:**
- `center: bevy_math::Vec3A` - The center of the bounding sphere
- `sphere: crate::Sphere` - The sphere

**Methods:**

- `fn new<impl Into<Vec3A>>(center: impl Trait, radius: f32) -> Self` - Constructs a bounding sphere from its center and radius.
- `fn from_point_cloud<impl Into<Isometry3d>, impl Copy + Into<Vec3A>>(isometry: impl Trait, points: &[impl Trait]) -> BoundingSphere` - Computes a [`BoundingSphere`] containing the given set of points,
- `fn radius(self: &Self) -> f32` - Get the radius of the bounding sphere
- `fn aabb_3d(self: &Self) -> Aabb3d` - Computes the smallest [`Aabb3d`] containing this [`BoundingSphere`].
- `fn closest_point<impl Into<Vec3A>>(self: &Self, point: impl Trait) -> Vec3A` - Finds the point on the bounding sphere that is closest to the given `point`.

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
- **BoundingVolume**
  - `fn center(self: &Self) -> <Self as >::Translation`
  - `fn half_size(self: &Self) -> <Self as >::HalfSize`
  - `fn visible_area(self: &Self) -> f32`
  - `fn contains(self: &Self, other: &Self) -> bool`
  - `fn merge(self: &Self, other: &Self) -> Self`
  - `fn grow<impl Into<Self::HalfSize>>(self: &Self, amount: impl Trait) -> Self`
  - `fn shrink<impl Into<Self::HalfSize>>(self: &Self, amount: impl Trait) -> Self`
  - `fn scale_around_center<impl Into<Self::HalfSize>>(self: &Self, scale: impl Trait) -> Self`
  - `fn translate_by<impl Into<Self::Translation>>(self: & mut Self, translation: impl Trait)`
  - `fn rotate_by<impl Into<Self::Rotation>>(self: & mut Self, rotation: impl Trait)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntersectsVolume**
  - `fn intersects(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **IntersectsVolume**
  - `fn intersects(self: &Self, aabb: &Aabb3d) -> bool`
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
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



