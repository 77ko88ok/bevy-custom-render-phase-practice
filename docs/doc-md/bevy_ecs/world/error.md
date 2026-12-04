**bevy_ecs > world > error**

# Module: world::error

## Contents

**Structs**

- [`EntityDespawnError`](#entitydespawnerror) - An error that occurs when a specified [`Entity`] could not be despawned.
- [`TryInsertBatchError`](#tryinsertbatcherror) - The error type returned by [`World::try_insert_batch`] and [`World::try_insert_batch_if_new`]
- [`TryRunScheduleError`](#tryrunscheduleerror) - The error type returned by [`World::try_run_schedule`] if the provided schedule does not exist.

**Enums**

- [`EntityComponentError`](#entitycomponenterror) - An error that occurs when dynamically retrieving components from an entity.
- [`EntityMutableFetchError`](#entitymutablefetcherror) - An error that occurs when fetching entities mutably from a world.
- [`ResourceFetchError`](#resourcefetcherror) - An error that occurs when getting a resource of a given type in a world.

---

## bevy_ecs::world::error::EntityComponentError

*Enum*

An error that occurs when dynamically retrieving components from an entity.

**Variants:**
- `MissingComponent(crate::component::ComponentId)` - The component with the given [`ComponentId`] does not exist on the entity.
- `AliasedMutability(crate::component::ComponentId)` - The component with the given [`ComponentId`] was requested mutably more than once.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::world::error::EntityDespawnError

*Struct*

An error that occurs when a specified [`Entity`] could not be despawned.

**Tuple Struct**: `(crate::EntityNotSpawnedError)`

**Traits:** Copy

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: EntityNotSpawnedError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::world::error::EntityMutableFetchError

*Enum*

An error that occurs when fetching entities mutably from a world.

**Variants:**
- `NotSpawned(crate::EntityNotSpawnedError)` - The entity is not spawned.
- `AliasedMutability(crate::Entity)` - The entity with the given ID was requested mutably more than once.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: EntityNotSpawnedError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::world::error::ResourceFetchError

*Enum*

An error that occurs when getting a resource of a given type in a world.

**Variants:**
- `NotRegistered` - The resource has never been initialized or registered with the world.
- `DoesNotExist(crate::component::ComponentId)` - The resource with the given [`ComponentId`] does not currently exist in the world.
- `NoResourceAccess(crate::component::ComponentId)` - Cannot get access to the resource with the given [`ComponentId`] in the world as it conflicts with an on going operation.
- `Immutable(crate::component::ComponentId)` - Tried to mutably fetch an immutable resource.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::world::error::TryInsertBatchError

*Struct*

The error type returned by [`World::try_insert_batch`] and [`World::try_insert_batch_if_new`]
if any of the provided entities do not exist.

[`World::try_insert_batch`]: crate::world::World::try_insert_batch
[`World::try_insert_batch_if_new`]: crate::world::World::try_insert_batch_if_new

**Fields:**
- `bundle_type: bevy_utils::prelude::DebugName` - The bundles' type name.
- `entities: alloc::vec::Vec<crate::Entity>` - The IDs of the provided entities that do not exist.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ecs::world::error::TryRunScheduleError

*Struct*

The error type returned by [`World::try_run_schedule`] if the provided schedule does not exist.

[`World::try_run_schedule`]: crate::world::World::try_run_schedule

**Tuple Struct**: `(crate::schedule::InternedScheduleLabel)`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



