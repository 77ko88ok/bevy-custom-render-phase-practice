**bevy_transform > components > transform**

# Module: components::transform

## Contents

**Structs**

- [`Transform`](#transform) - Describe the position of an entity. If the entity has a parent, the position is relative
- [`TransformTreeChanged`](#transformtreechanged) - An optimization for transform propagation. This ZST marker component uses change detection to

---

## bevy_transform::components::transform::Transform

*Struct*

Describe the position of an entity. If the entity has a parent, the position is relative
to its parent position.

* To place or move an entity, you should set its [`Transform`].
* To get the global transform of an entity, you should get its [`GlobalTransform`].
* To be displayed, an entity must have both a [`Transform`] and a [`GlobalTransform`].
  [`GlobalTransform`] is automatically inserted whenever [`Transform`] is inserted.

Transforms compose from right to left: if `t1` and `t2` are transforms, then `t1 * t2`
corresponds to applying `t2` *first*, *then* applying `t1`.

## [`Transform`] and [`GlobalTransform`]

[`Transform`] is the position of an entity relative to its parent position, or the reference
frame if it doesn't have a [`ChildOf`](bevy_ecs::hierarchy::ChildOf) component.

[`GlobalTransform`] is the position of an entity relative to the reference frame.

[`GlobalTransform`] is updated from [`Transform`] in the [`TransformSystems::Propagate`]
system set.

This system runs during [`PostUpdate`](bevy_app::PostUpdate). If you
update the [`Transform`] of an entity during this set or after, you will notice a 1 frame lag
before the [`GlobalTransform`] is updated.

[`TransformSystems::Propagate`]: crate::TransformSystems::Propagate

# Examples

- [`transform`][transform_example]

[transform_example]: https://github.com/bevyengine/bevy/blob/latest/examples/transforms/transform.rs

**Fields:**
- `translation: bevy_math::Vec3` - Position of the entity. In 2d, the last value of the `Vec3` is used for z-ordering.
- `rotation: bevy_math::Quat` - Rotation of the entity.
- `scale: bevy_math::Vec3` - Scale of the entity.

**Methods:**

- `fn from_xyz(x: f32, y: f32, z: f32) -> Self` - Creates a new [`Transform`] at the position `(x, y, z)`. In 2d, the `z` component
- `fn from_matrix(world_from_local: Mat4) -> Self` - Extracts the translation, rotation, and scale from `matrix`. It must be a 3d affine
- `fn from_translation(translation: Vec3) -> Self` - Creates a new [`Transform`], with `translation`. Rotation will be 0 and scale 1 on
- `fn from_rotation(rotation: Quat) -> Self` - Creates a new [`Transform`], with `rotation`. Translation will be 0 and scale 1 on
- `fn from_scale(scale: Vec3) -> Self` - Creates a new [`Transform`], with `scale`. Translation will be 0 and rotation 0 on
- `fn from_isometry(iso: Isometry3d) -> Self` - Creates a new [`Transform`] that is equivalent to the given [isometry].
- `fn looking_at<impl TryInto<Dir3>>(self: Self, target: Vec3, up: impl Trait) -> Self` - Returns this [`Transform`] with a new rotation so that [`Transform::forward`]
- `fn looking_to<impl TryInto<Dir3>, impl TryInto<Dir3>>(self: Self, direction: impl Trait, up: impl Trait) -> Self` - Returns this [`Transform`] with a new rotation so that [`Transform::forward`]
- `fn aligned_by<impl TryInto<Dir3>, impl TryInto<Dir3>, impl TryInto<Dir3>, impl TryInto<Dir3>>(self: Self, main_axis: impl Trait, main_direction: impl Trait, secondary_axis: impl Trait, secondary_direction: impl Trait) -> Self` - Rotates this [`Transform`] so that the `main_axis` vector, reinterpreted in local coordinates, points
- `fn with_translation(self: Self, translation: Vec3) -> Self` - Returns this [`Transform`] with a new translation.
- `fn with_rotation(self: Self, rotation: Quat) -> Self` - Returns this [`Transform`] with a new rotation.
- `fn with_scale(self: Self, scale: Vec3) -> Self` - Returns this [`Transform`] with a new scale.
- `fn to_matrix(self: &Self) -> Mat4` - Computes the 3d affine transformation matrix from this transform's translation,
- `fn compute_affine(self: &Self) -> Affine3A` - Returns the 3d affine transformation matrix from this transforms translation,
- `fn local_x(self: &Self) -> Dir3` - Get the unit vector in the local `X` direction.
- `fn left(self: &Self) -> Dir3` - Equivalent to [`-local_x()`][Transform::local_x()]
- `fn right(self: &Self) -> Dir3` - Equivalent to [`local_x()`][Transform::local_x()]
- `fn local_y(self: &Self) -> Dir3` - Get the unit vector in the local `Y` direction.
- `fn up(self: &Self) -> Dir3` - Equivalent to [`local_y()`][Transform::local_y]
- `fn down(self: &Self) -> Dir3` - Equivalent to [`-local_y()`][Transform::local_y]
- `fn local_z(self: &Self) -> Dir3` - Get the unit vector in the local `Z` direction.
- `fn forward(self: &Self) -> Dir3` - Equivalent to [`-local_z()`][Transform::local_z]
- `fn back(self: &Self) -> Dir3` - Equivalent to [`local_z()`][Transform::local_z]
- `fn rotate(self: & mut Self, rotation: Quat)` - Rotates this [`Transform`] by the given rotation.
- `fn rotate_axis(self: & mut Self, axis: Dir3, angle: f32)` - Rotates this [`Transform`] around the given `axis` by `angle` (in radians).
- `fn rotate_x(self: & mut Self, angle: f32)` - Rotates this [`Transform`] around the `X` axis by `angle` (in radians).
- `fn rotate_y(self: & mut Self, angle: f32)` - Rotates this [`Transform`] around the `Y` axis by `angle` (in radians).
- `fn rotate_z(self: & mut Self, angle: f32)` - Rotates this [`Transform`] around the `Z` axis by `angle` (in radians).
- `fn rotate_local(self: & mut Self, rotation: Quat)` - Rotates this [`Transform`] by the given `rotation`.
- `fn rotate_local_axis(self: & mut Self, axis: Dir3, angle: f32)` - Rotates this [`Transform`] around its local `axis` by `angle` (in radians).
- `fn rotate_local_x(self: & mut Self, angle: f32)` - Rotates this [`Transform`] around its local `X` axis by `angle` (in radians).
- `fn rotate_local_y(self: & mut Self, angle: f32)` - Rotates this [`Transform`] around its local `Y` axis by `angle` (in radians).
- `fn rotate_local_z(self: & mut Self, angle: f32)` - Rotates this [`Transform`] around its local `Z` axis by `angle` (in radians).
- `fn translate_around(self: & mut Self, point: Vec3, rotation: Quat)` - Translates this [`Transform`] around a `point` in space.
- `fn rotate_around(self: & mut Self, point: Vec3, rotation: Quat)` - Rotates this [`Transform`] around a `point` in space.
- `fn look_at<impl TryInto<Dir3>>(self: & mut Self, target: Vec3, up: impl Trait)` - Rotates this [`Transform`] so that [`Transform::forward`] points towards the `target` position,
- `fn look_to<impl TryInto<Dir3>, impl TryInto<Dir3>>(self: & mut Self, direction: impl Trait, up: impl Trait)` - Rotates this [`Transform`] so that [`Transform::forward`] points in the given `direction`
- `fn align<impl TryInto<Dir3>, impl TryInto<Dir3>, impl TryInto<Dir3>, impl TryInto<Dir3>>(self: & mut Self, main_axis: impl Trait, main_direction: impl Trait, secondary_axis: impl Trait, secondary_direction: impl Trait)` - Rotates this [`Transform`] so that the `main_axis` vector, reinterpreted in local coordinates, points
- `fn mul_transform(self: &Self, transform: Transform) -> Self` - Multiplies `self` with `transform` component by component, returning the
- `fn transform_point(self: &Self, point: Vec3) -> Vec3` - Transforms the given `point`, applying scale, rotation and translation.
- `fn transform_vector(self: &Self, vector: Vec3) -> Vec3` - Transforms the given `vector`, applying scale and rotation only, not translation.
- `fn is_finite(self: &Self) -> bool` - Returns `true` if, and only if, translation, rotation and scale all are
- `fn to_isometry(self: &Self) -> Isometry3d` - Get the [isometry] defined by this transform's rotation and translation, ignoring scale.

**Traits:** Copy

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Mul**
  - `fn mul(self: Self, global_transform: GlobalTransform) -> <Self as >::Output`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Mul**
  - `fn mul(self: Self, transform: Transform) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **From**
  - `fn from(transform: GlobalTransform) -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **TransformPoint**
  - `fn transform_point<impl Into<Vec3>>(self: &Self, point: impl Trait) -> Vec3`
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
- **Mul**
  - `fn mul(self: Self, value: Vec3) -> <Self as >::Output`



## bevy_transform::components::transform::TransformTreeChanged

*Struct*

An optimization for transform propagation. This ZST marker component uses change detection to
mark all entities of the hierarchy as "dirty" if any of their descendants have a changed
`Transform`. If this component is *not* marked `is_changed()`, propagation will halt.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



