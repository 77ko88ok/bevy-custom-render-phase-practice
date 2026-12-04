**bevy_transform > systems**

# Module: systems

## Contents

**Enums**

- [`StaticTransformOptimizations`](#statictransformoptimizations) - Configure the behavior of static scene optimizations for [`Transform`] propagation.

**Functions**

- [`mark_dirty_trees`](#mark_dirty_trees) - Optimization for static scenes.
- [`propagate_transforms_for`](#propagate_transforms_for) - Generic system that propagates transforms,
- [`sync_simple_transforms`](#sync_simple_transforms) - Update [`GlobalTransform`] component of entities that aren't in the hierarchy

---

## bevy_transform::systems::StaticTransformOptimizations

*Enum*

Configure the behavior of static scene optimizations for [`Transform`] propagation.

For scenes with many static entities, it is much faster to track trees of unchanged
[`Transform`]s and skip these during the expensive transform propagation step. If your scene is
very dynamic, the cost of tracking these trees can exceed the performance benefits. By default,
static scene optimization is enabled.

**Variants:**
- `Enabled` - Enable static scene optimizations.
- `Disabled` - Disable static scene optimizations.

**Methods:**

- `fn is_enabled(self: &Self) -> bool` - Returns `true` if static scene optimizations are enabled.

**Traits:** Resource, Eq

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_transform::systems::mark_dirty_trees

*Function*

Optimization for static scenes.

Propagates a "dirty bit" up the hierarchy towards ancestors. Transform propagation can ignore
entire subtrees of the hierarchy if it encounters an entity without the dirty bit.

Configure behavior with [`StaticTransformOptimizations`].

```rust
fn mark_dirty_trees(changed: Query<Entity, Or<(Changed<crate::Transform>, Changed<ChildOf>, Added<crate::GlobalTransform>)>>, orphaned: RemovedComponents<ChildOf>, transforms: Query<& mut crate::TransformTreeChanged>, parents: Query<&ChildOf>, static_optimizations: Res<StaticTransformOptimizations>, shared_bitset: Local<alloc::vec::Vec<core::sync::atomic::AtomicU64>>, local_bitset: Local<bevy_utils::Parallel<alloc::vec::Vec<u64>>>, consumer_channels: Local<bevy_utils::BufferedChannel<Entity>>, traversal_channels: Local<bevy_utils::BufferedChannel<Entity>>)
```



## bevy_transform::systems::propagate_transforms_for

*Function*

Generic system that propagates transforms,
using [`TransformHelper`] for any entity matching the filter `F`.
Useful for moving and rendering in the same frame.

```rust
fn propagate_transforms_for<F>(tf_helper: crate::helper::TransformHelper, query: Query<(Entity, & mut crate::GlobalTransform), F>)
```



## bevy_transform::systems::sync_simple_transforms

*Function*

Update [`GlobalTransform`] component of entities that aren't in the hierarchy

Third party plugins should ensure that this is used in concert with
[`propagate_parent_transforms`] and [`mark_dirty_trees`].

```rust
fn sync_simple_transforms(query: ParamSet<(Query<(&crate::Transform, & mut crate::GlobalTransform), (Or<(Changed<crate::Transform>, Added<crate::GlobalTransform>)>, Without<ChildOf>, Without<Children>)>, Query<(Ref<crate::Transform>, & mut crate::GlobalTransform), (Without<ChildOf>, Without<Children>)>)>, orphaned: RemovedComponents<ChildOf>)
```



