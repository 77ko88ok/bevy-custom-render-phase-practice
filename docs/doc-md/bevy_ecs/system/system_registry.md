**bevy_ecs > system > system_registry**

# Module: system::system_registry

## Contents

**Structs**

- [`CachedSystemId`](#cachedsystemid) - A cached [`SystemId`] distinguished by the unique function type of its system.
- [`RegisteredSystem`](#registeredsystem) - A small wrapper for [`BoxedSystem`] that also keeps track whether or not the system has been initialized.
- [`RegisteredSystemDespawner`](#registeredsystemdespawner) - A resource that stores the channel for despawning unused registered system
- [`RemovedSystem`](#removedsystem) - A system that has been removed from the registry.
- [`StrongSystemHandle`](#strongsystemhandle) - A strong handle for a registered system that despawns the entity when dropped.
- [`SystemHandleValue`](#systemhandlevalue) - Stores an [`Arc<Mutex<SystemHandleOrValue<I, O>>>`].
- [`SystemId`](#systemid) - An identifier for a registered system.
- [`SystemIdMarker`](#systemidmarker) - Marker [`Component`](bevy_ecs::component::Component) for identifying [`SystemId`] [`Entity`]s.

**Enums**

- [`RegisteredSystemError`](#registeredsystemerror) - An operation with stored systems failed.
- [`SystemHandle`](#systemhandle) - A maybe-strong handle to an entity acting as a registered system. Strong
- [`SystemHandleTemplate`](#systemhandletemplate) - A [`Template`] that produces a [`SystemHandle`].

**Functions**

- [`despawn_unused_registered_systems`](#despawn_unused_registered_systems) - A system that despawns any registered system entities whose [`SystemHandle`]
- [`system_value`](#system_value) - This will create a new [`SystemHandleTemplate`] for the given `system` value.

---

## bevy_ecs::system::system_registry::CachedSystemId

*Struct*

A cached [`SystemId`] distinguished by the unique function type of its system.

This resource is inserted by [`World::register_system_cached`].

**Generic Parameters:**
- S

**Fields:**
- `entity: crate::entity::Entity` - The cached `SystemId` as an `Entity`.

**Methods:**

- `fn new<I, O>(id: SystemId<I, O>) -> Self` - Creates a new `CachedSystemId` struct given a `SystemId`.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ecs::system::system_registry::RegisteredSystem

*Struct*

A small wrapper for [`BoxedSystem`] that also keeps track whether or not the system has been initialized.

**Generic Parameters:**
- I
- O

**Methods:**

- `fn new(system: BoxedSystem<I, O>) -> Self` - Create an uninitialized [`RegisteredSystem`] component with the provided boxed system

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ecs::system::system_registry::RegisteredSystemDespawner

*Struct*

A resource that stores the channel for despawning unused registered system
entities.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::system::system_registry::RegisteredSystemError

*Enum*

An operation with stored systems failed.

**Generic Parameters:**
- I
- O

**Variants:**
- `SystemIdNotRegistered(SystemId<I, O>)` - A system was run by id, but no system with that id was found.
- `SystemNotCached` - A cached system was removed by value, but no system with its type was found.
- `MissingRegisteredSystemComponent(SystemId<I, O>)` - The `RegisteredSystem` component is missing.
- `SelfRemove(SystemId<I, O>)` - A system tried to remove itself.
- `Skipped(crate::SystemParamValidationError)` - System could not be run due to parameters that failed validation.
- `Failed(crate::error::BevyError)` - System returned an error or failed required parameter validation.
- `IncorrectType(SystemId<I, O>, SystemIdMarker)` - [`SystemId`] had different input and/or output types than [`SystemIdMarker`]
- `SystemMissing(SystemId<I, O>)` - System is not present in the `RegisteredSystem` component.

**Traits:** Error

**Trait Implementations:**

- **From**
  - `fn from(value: RunSystemError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::system::system_registry::RemovedSystem

*Struct*

A system that has been removed from the registry.
It contains the system and whether or not it has been initialized.

This struct is returned by [`World::unregister_system`].

**Generic Parameters:**
- I
- O

**Methods:**

- `fn initialized(self: &Self) -> bool` - Is the system initialized?
- `fn system(self: Self) -> BoxedSystem<I, O>` - The system removed from the storage.



## bevy_ecs::system::system_registry::StrongSystemHandle

*Struct*

A strong handle for a registered system that despawns the entity when dropped.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_ecs::system::system_registry::SystemHandle

*Enum*

A maybe-strong handle to an entity acting as a registered system. Strong
handles are created by [`World::register_tracked_system`] or
[`World::register_tracked_boxed_system`].

Strong handles provide automatic cleanup of registered systems once all clones
of the handle are dropped, while weak handles do not. However, the **existence
of a strong handle does not prevent the registered system entity from being
despawned manually**, like with [`World::unregister_system`] or
[`World::unregister_system_cached`].

# Cleanup

Registered system entities are cleaned up by the [`despawn_unused_registered_systems`]
system, which is automatically added to the default app by the `bevy_app`
crate when the "std" feature is enabled. If not using the default app, the
"std" feature, or `bevy_app` in general, consider running this system
yourself to ensure proper cleanup of registered systems.

**Generic Parameters:**
- I
- O

**Variants:**
- `Strong(bevy_platform::sync::Arc<StrongSystemHandle>)` - A strong handle keeps the system entity alive as long as the handle
- `Weak(SystemId<I, O>)` - A weak handle does not keep the system entity alive.

**Methods:**

- `fn entity(self: &Self) -> Entity` - Returns the [`Entity`] of the registered system associated with this handle.

**Traits:** FromTemplate, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &SystemId<I, O>) -> bool`
- **From**
  - `fn from(id: SystemId<I, O>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::system::system_registry::SystemHandleTemplate

*Enum*

A [`Template`] that produces a [`SystemHandle`].

**Generic Parameters:**
- I
- O

**Variants:**
- `Handle(SystemHandle<I, O>)` - Creates a [`SystemHandle`] by cloning the given [`SystemHandle`] value.
- `Value(SystemHandleValue<I, O>)` - Creates a [`SystemHandle`] by registering the given system value using

**Methods:**

- `fn value<M, impl IntoSystem<I, O, M>>(system: impl Trait) -> Self` - This will create a new [`SystemHandleTemplate`] for the given `system` value.

**Trait Implementations:**

- **From**
  - `fn from(system: BoxedSystem<I, O>) -> Self`
- **From**
  - `fn from(handle: SystemHandle<I, O>) -> Self`
- **From**
  - `fn from(id: SystemId<I, O>) -> Self`
- **Template**
  - `fn build_template(self: &Self, context: & mut TemplateContext) -> crate::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::system::system_registry::SystemHandleValue

*Struct*

Stores an [`Arc<Mutex<SystemHandleOrValue<I, O>>>`].

**Generic Parameters:**
- I
- O

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::system_registry::SystemId

*Struct*

An identifier for a registered system.

These are opaque identifiers, keyed to a specific [`World`],
and are created via [`World::register_system`].

**Generic Parameters:**
- I
- O

**Methods:**

- `fn entity(self: Self) -> Entity` - Transforms a [`SystemId`] into the [`Entity`] that holds the one-shot system's state.
- `fn from_entity(entity: Entity) -> Self` - Create [`SystemId`] from an [`Entity`]. Useful when you only have entity handles to avoid

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(handle: SystemHandle<I, O>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(handle: &SystemHandle<I, O>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## bevy_ecs::system::system_registry::SystemIdMarker

*Struct*

Marker [`Component`](bevy_ecs::component::Component) for identifying [`SystemId`] [`Entity`]s.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::system_registry::despawn_unused_registered_systems

*Function*

A system that despawns any registered system entities whose [`SystemHandle`]
reference count has reached zero.

```rust
fn despawn_unused_registered_systems(despawner: crate::If<crate::Res<RegisteredSystemDespawner>>, commands: crate::Commands)
```



## bevy_ecs::system::system_registry::system_value

*Function*

This will create a new [`SystemHandleTemplate`] for the given `system` value.
This makes it possible to define systems "inline" in templates / scenes that
produce a [`SystemHandle`].

```rust
fn system_value<I, O, M, impl IntoSystem<I, O, M>>(system: impl Trait) -> SystemHandleTemplate<I, O>
```



