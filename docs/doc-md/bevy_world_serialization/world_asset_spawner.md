**bevy_world_serialization > world_asset_spawner**

# Module: world_asset_spawner

## Contents

**Structs**

- [`InstanceId`](#instanceid) - Unique id identifying a world instance.
- [`WorldInstance`](#worldinstance) - [`InstanceId`] of a spawned world asset. It can be used with the [`WorldInstanceSpawner`] to
- [`WorldInstanceReady`](#worldinstanceready) - Triggered on a world instance's parent entity when [`WorldInstance`](`crate::WorldInstance`) becomes ready to use.
- [`WorldInstanceSpawner`](#worldinstancespawner) - Handles spawning and despawning world instances, either synchronously or batched through the [`world_instance_spawner_system`].

**Enums**

- [`WorldInstanceSpawnError`](#worldinstancespawnerror) - Errors that can occur when spawning a world asset.

**Functions**

- [`world_instance_spawner`](#world_instance_spawner) - System that will spawn instances from the [`WorldAssetRoot`] and [`DynamicWorldRoot`] components.
- [`world_instance_spawner_system`](#world_instance_spawner_system) - System that handles scheduled world asset instance spawning and despawning through a [`WorldInstanceSpawner`].

---

## bevy_world_serialization::world_asset_spawner::InstanceId

*Struct*

Unique id identifying a world instance.

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_world_serialization::world_asset_spawner::WorldInstance

*Struct*

[`InstanceId`] of a spawned world asset. It can be used with the [`WorldInstanceSpawner`] to
interact with the spawned world asset.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_world_serialization::world_asset_spawner::WorldInstanceReady

*Struct*

Triggered on a world instance's parent entity when [`WorldInstance`](`crate::WorldInstance`) becomes ready to use.

See also [`On`], [`WorldInstanceSpawner::instance_is_ready`].

[`On`]: bevy_ecs::observer::On

**Fields:**
- `entity: bevy_ecs::Entity` - The entity whose world instance is ready.
- `instance_id: InstanceId` - Instance which has been spawned.

**Traits:** Eq, Copy, Event

**Trait Implementations:**

- **EntityEvent**
  - `fn event_target(self: &Self) -> bevy_ecs::entity::Entity`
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
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawnError

*Enum*

Errors that can occur when spawning a world asset.

**Variants:**
- `UnregisteredComponent{ type_path: String }` - `WorldAsset` contains an unregistered component type.
- `UnregisteredResource{ type_path: String }` - `WorldAsset` contains an unregistered resource type.
- `UnregisteredType{ std_type_name: bevy_utils::prelude::DebugName }` - `WorldAsset` contains an unregistered type.
- `UnregisteredButReflectedType{ type_path: String }` - `WorldAsset` contains an unregistered type which has a `TypePath`.
- `NoRepresentedType{ type_path: String }` - `WorldAsset` contains a proxy without a represented type.
- `NonExistentDynamicWorld{ id: bevy_asset::AssetId<crate::DynamicWorld> }` - Dynamic world with the given id does not exist.
- `NonExistentWorldAsset{ id: bevy_asset::AssetId<crate::WorldAsset> }` - `WorldAsset` with the given id does not exist.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner

*Struct*

Handles spawning and despawning world instances, either synchronously or batched through the [`world_instance_spawner_system`].

Synchronous methods: (`WorldAsset` operations will take effect immediately)
- [`spawn_sync`](Self::spawn_sync)
- [`spawn_dynamic_sync`](Self::spawn_dynamic_sync)
- [`despawn_sync`](Self::despawn_sync)
- [`despawn_dynamic_sync`](Self::despawn_dynamic_sync)
- [`despawn_instance_sync`](Self::despawn_instance_sync)
- [`update_spawned_instances`](Self::update_spawned_instances)
- [`update_spawned_dynamic_worlds`](Self::update_spawned_dynamic_worlds)
- [`spawn_queued_instances`](Self::spawn_queued_instances)
- [`despawn_queued_world_asset_instances`](Self::despawn_queued_world_asset_instances)
- [`despawn_queued_dynamic_world_instances`](Self::despawn_queued_dynamic_world_instances)

Deferred methods: (`WorldAsset` operations will be processed when the [`world_instance_spawner_system`] is run)
- [`spawn_dynamic`](Self::spawn_dynamic)
- [`spawn_dynamic_as_child`](Self::spawn_dynamic_as_child)
- [`spawn`](Self::spawn)
- [`spawn_as_child`](Self::spawn_as_child)
- [`despawn`](Self::despawn)
- [`despawn_dynamic`](Self::despawn_dynamic)
- [`despawn_instance`](Self::despawn_instance)

**Methods:**

- `fn spawn_dynamic<impl Into<Handle<DynamicWorld>>>(self: & mut Self, id: impl Trait) -> InstanceId` - Schedule the spawn of a new instance of the provided dynamic world.
- `fn spawn_dynamic_as_child<impl Into<Handle<DynamicWorld>>>(self: & mut Self, id: impl Trait, parent: Entity) -> InstanceId` - Schedule the spawn of a new instance of the provided dynamic world as a child of `parent`.
- `fn spawn<impl Into<Handle<WorldAsset>>>(self: & mut Self, id: impl Trait) -> InstanceId` - Schedule the spawn of a new instance of the provided world asset.
- `fn spawn_as_child<impl Into<Handle<WorldAsset>>>(self: & mut Self, id: impl Trait, parent: Entity) -> InstanceId` - Schedule the spawn of a new instance of the provided world asset as a child of `parent`.
- `fn despawn<impl Into<AssetId<WorldAsset>>>(self: & mut Self, id: impl Trait)` - Schedule the despawn of all instances of the provided world asset.
- `fn despawn_dynamic<impl Into<AssetId<DynamicWorld>>>(self: & mut Self, id: impl Trait)` - Schedule the despawn of all instances of the provided dynamic world.
- `fn despawn_instance(self: & mut Self, instance_id: InstanceId)` - Schedule the despawn of a world asset instance, removing all its entities from the world.
- `fn unregister_instance(self: & mut Self, instance_id: InstanceId)` - This will remove all records of this instance, without despawning any entities.
- `fn despawn_sync<impl Into<AssetId<WorldAsset>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<(), WorldInstanceSpawnError>` - Immediately despawns all instances of a world asset.
- `fn despawn_dynamic_sync<impl Into<AssetId<DynamicWorld>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<(), WorldInstanceSpawnError>` - Immediately despawns all instances of a dynamic world.
- `fn despawn_instance_sync(self: & mut Self, world: & mut World, instance_id: &InstanceId)` - Immediately despawns a world asset instance, removing all its entities from the world.
- `fn spawn_dynamic_sync<impl Into<AssetId<DynamicWorld>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<InstanceId, WorldInstanceSpawnError>` - Immediately spawns a new instance of the provided dynamic world.
- `fn spawn_sync<impl Into<AssetId<WorldAsset>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<InstanceId, WorldInstanceSpawnError>` - Immediately spawns a new instance of the provided world asset.
- `fn update_spawned_instances(self: & mut Self, world: & mut World, world_asset_ids: &[AssetId<WorldAsset>]) -> Result<(), WorldInstanceSpawnError>` - Iterate through all instances of the provided worlds and update those immediately.
- `fn update_spawned_dynamic_worlds(self: & mut Self, world: & mut World, dynamic_world_ids: &[AssetId<DynamicWorld>]) -> Result<(), WorldInstanceSpawnError>` - Iterate through all instances of the provided dynamic worlds and update those immediately.
- `fn despawn_queued_world_asset_instances(self: & mut Self, world: & mut World) -> Result<(), WorldInstanceSpawnError>` - Immediately despawns all instances scheduled for despawn by despawning their instances.
- `fn despawn_queued_dynamic_world_instances(self: & mut Self, world: & mut World)` - Immediately despawns all world asset instances scheduled for despawn.
- `fn spawn_queued_instances(self: & mut Self, world: & mut World) -> Result<(), WorldInstanceSpawnError>` - Immediately spawns all instances scheduled for spawn.
- `fn instance_is_ready(self: &Self, instance_id: InstanceId) -> bool` - Check that a world asset instance spawned previously is ready to use
- `fn iter_instance_entities(self: &Self, instance_id: InstanceId) -> impl Trait` - Get an iterator over the entities in an instance, once it's spawned.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_world_serialization::world_asset_spawner::world_instance_spawner

*Function*

System that will spawn instances from the [`WorldAssetRoot`] and [`DynamicWorldRoot`] components.

```rust
fn world_instance_spawner(commands: bevy_ecs::Commands, world_assets_to_spawn: bevy_ecs::Query<(bevy_ecs::Entity, &crate::WorldAssetRoot, Option<& mut WorldInstance>), (bevy_ecs::Changed<crate::WorldAssetRoot>, bevy_ecs::Without<crate::DynamicWorldRoot>)>, dynamic_worlds_to_spawn: bevy_ecs::Query<(bevy_ecs::Entity, &crate::DynamicWorldRoot, Option<& mut WorldInstance>), (bevy_ecs::Changed<crate::DynamicWorldRoot>, bevy_ecs::Without<crate::WorldAssetRoot>)>, world_asset_spawner: bevy_ecs::change_detection::ResMut<WorldInstanceSpawner>)
```



## bevy_world_serialization::world_asset_spawner::world_instance_spawner_system

*Function*

System that handles scheduled world asset instance spawning and despawning through a [`WorldInstanceSpawner`].

```rust
fn world_instance_spawner_system(world: & mut bevy_ecs::World)
```



