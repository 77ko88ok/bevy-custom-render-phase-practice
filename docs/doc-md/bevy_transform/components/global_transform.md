**bevy_transform > components > global_transform**

# Module: components::global_transform

## Contents

**Structs**

- [`GlobalTransform`](#globaltransform) - [`GlobalTransform`] is an affine transformation from entity-local coordinates to worldspace coordinates.

---

## bevy_transform::components::global_transform::GlobalTransform

*Struct*

[`GlobalTransform`] is an affine transformation from entity-local coordinates to worldspace coordinates.

You cannot directly mutate [`GlobalTransform`]; instead, you change an entity's transform by manipulating
its [`Transform`], which indirectly causes Bevy to update its [`GlobalTransform`].

* To get the global transform of an entity, you should get its [`GlobalTransform`].
* For transform hierarchies to work correctly, you must have both a [`Transform`] and a [`GlobalTransform`].
  [`GlobalTransform`] is automatically inserted whenever [`Transform`] is inserted.

## [`Transform`] and [`GlobalTransform`]

[`Transform`] transforms an entity relative to its parent's reference frame, or relative to world space coordinates,
if it doesn't have a [`ChildOf`](bevy_ecs::hierarchy::ChildOf) component.

[`GlobalTransform`] is managed by Bevy; it is computed by successively applying the [`Transform`] of each ancestor
entity which has a Transform. This is done automatically by Bevy-internal systems in the [`TransformSystems::Propagate`]
system set.

This system runs during [`PostUpdate`](bevy_app::PostUpdate). If you
update the [`Transform`] of an entity in this schedule or after, you will notice a 1 frame lag
before the [`GlobalTransform`] is updated.

[`TransformSystems::Propagate`]: crate::TransformSystems::Propagate

# Examples

- [`transform`][transform_example]

[transform_example]: https://github.com/bevyengine/bevy/blob/latest/examples/transforms/transform.rs

**Tuple Struct**: `()`

**Methods:**

- `fn to_matrix(self: &Self) -> Mat4` - Returns the 3d affine transformation matrix as a [`Mat4`].
- `fn affine(self: &Self) -> Affine3A` - Returns the 3d affine transformation matrix as an [`Affine3A`].
- `fn compute_transform(self: &Self) -> Transform` - Returns the transformation as a [`Transform`].
- `fn to_isometry(self: &Self) -> Isometry3d` - Computes a Scale-Rotation-Translation decomposition of the transformation and returns
- `fn reparented_to(self: &Self, parent: &GlobalTransform) -> Transform` - Returns the [`Transform`] `self` would have if it was a child of an entity
- `fn to_scale_rotation_translation(self: &Self) -> (Vec3, Quat, Vec3)` - Extracts `scale`, `rotation` and `translation` from `self`.
- `fn right(self: &Self) -> Dir3` - Return the local right vector (X).
- `fn left(self: &Self) -> Dir3` - Return the local left vector (-X).
- `fn up(self: &Self) -> Dir3` - Return the local up vector (Y).
- `fn down(self: &Self) -> Dir3` - Return the local down vector (-Y).
- `fn back(self: &Self) -> Dir3` - Return the local back vector (Z).
- `fn forward(self: &Self) -> Dir3` - Return the local forward vector (-Z).
- `fn translation(self: &Self) -> Vec3` - Get the translation as a [`Vec3`].
- `fn translation_vec3a(self: &Self) -> Vec3A` - Get the translation as a [`Vec3A`].
- `fn rotation(self: &Self) -> Quat` - Get the rotation as a [`Quat`].
- `fn scale(self: &Self) -> Vec3` - Get the scale as a [`Vec3`].
- `fn radius_vec3a(self: &Self, extents: Vec3A) -> f32` - Get an upper bound of the radius from the given `extents`.
- `fn transform_point(self: &Self, point: Vec3) -> Vec3` - Transforms the given point from local space to global space, applying shear, scale, rotation and translation.
- `fn transform_vector(self: &Self, vector: Vec3) -> Vec3` - Transforms the given vector from local space to global space, applying
- `fn mul_transform(self: &Self, transform: Transform) -> Self` - Multiplies `self` with `transform` component by component, returning the

**Traits:** Copy

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, global_transform: GlobalTransform) -> <Self as >::Output`
- **From**
  - `fn from(world_from_local: Mat4) -> Self`
- **From**
  - `fn from(transform: Transform) -> Self`
- **Default**
  - `fn default() -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **From**
  - `fn from(value: Affine3A) -> Self`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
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
- **TransformPoint**
  - `fn transform_point<impl Into<Vec3>>(self: &Self, point: impl Trait) -> Vec3`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, transform: Transform) -> <Self as >::Output`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, value: Vec3) -> <Self as >::Output`



