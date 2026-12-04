**bevy_transform > helper**

# Module: helper

## Contents

**Structs**

- [`TransformHelper`](#transformhelper) - System parameter for computing up-to-date [`GlobalTransform`]s.

**Enums**

- [`ComputeGlobalTransformError`](#computeglobaltransformerror) - Error returned by [`TransformHelper::compute_global_transform`].

---

## bevy_transform::helper::ComputeGlobalTransformError

*Enum*

Error returned by [`TransformHelper::compute_global_transform`].

**Variants:**
- `MissingTransform(bevy_ecs::prelude::Entity)` - The entity or one of its ancestors is missing the [`Transform`] component.
- `NoSuchEntity(bevy_ecs::entity::EntityNotSpawnedError)` - The entity does not exist.
- `MalformedHierarchy(bevy_ecs::entity::EntityNotSpawnedError)` - An ancestor is missing.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_transform::helper::TransformHelper

*Struct*

System parameter for computing up-to-date [`GlobalTransform`]s.

Computing an entity's [`GlobalTransform`] can be expensive so it is recommended
you use the [`GlobalTransform`] component stored on the entity, unless you need
a [`GlobalTransform`] that reflects the changes made to any [`Transform`]s since
the last time the transform propagation systems ran.

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn compute_global_transform(self: &Self, entity: Entity) -> Result<GlobalTransform, ComputeGlobalTransformError>` - Computes the [`GlobalTransform`] of the given entity from the [`Transform`] component on it and its ancestors.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



