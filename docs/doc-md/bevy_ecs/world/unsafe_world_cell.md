**bevy_ecs > world > unsafe_world_cell**

# Module: world::unsafe_world_cell

## Contents

**Structs**

- [`UnsafeEntityCell`](#unsafeentitycell) - An interior-mutable reference to a particular [`Entity`] and all of its components
- [`UnsafeWorldCell`](#unsafeworldcell) - Variant of the [`World`] where resource and component accesses take `&self`, and the responsibility to avoid

**Enums**

- [`GetEntityMutByIdError`](#getentitymutbyiderror) - Error that may be returned when calling [`UnsafeEntityCell::get_mut_by_id`].

---

## bevy_ecs::world::unsafe_world_cell::GetEntityMutByIdError

*Enum*

Error that may be returned when calling [`UnsafeEntityCell::get_mut_by_id`].

**Variants:**
- `InfoNotFound` - The [`ComponentInfo`](crate::component::ComponentInfo) could not be found.
- `ComponentIsImmutable` - The [`Component`] is immutable. Creating a mutable reference violates its
- `ComponentNotFound` - This [`Entity`] does not have the desired [`Component`].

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



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell

*Struct*

An interior-mutable reference to a particular [`Entity`] and all of its components

**Generic Parameters:**
- 'w

**Methods:**

- `fn id(self: Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn location(self: Self) -> EntityLocation` - Gets metadata indicating the location where the current entity is stored.
- `fn archetype(self: Self) -> &'w Archetype` - Returns the archetype that the current entity belongs to.
- `fn world(self: Self) -> UnsafeWorldCell<'w>` - Gets the world that the current entity belongs to.
- `fn contains<T>(self: Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get<T>(self: Self) -> Option<&'w T>` - # Safety
- `fn get_ref<T>(self: Self) -> Option<Ref<'w, T>>` - # Safety
- `fn get_change_ticks<T>(self: Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_changed_by<T>(self: Self) -> Option<MaybeLocation>` - Get the [`MaybeLocation`] from where the given [`Component`] was last changed from.
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change
- `fn get_mut<T>(self: Self) -> Option<Mut<'w, T>>` - # Safety
- `fn get_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>` - # Safety
- `fn get_by_id(self: Self, component_id: ComponentId) -> Option<Ptr<'w>>` - Gets the component of the given [`ComponentId`] from the entity.
- `fn get_mut_by_id(self: Self, component_id: ComponentId) -> Result<MutUntyped<'w>, GetEntityMutByIdError>` - Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
- `fn get_mut_assume_mutable_by_id(self: Self, component_id: ComponentId) -> Result<MutUntyped<'w>, GetEntityMutByIdError>` - Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
- `fn spawned_by(self: Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.
- `fn spawn_tick(self: Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell

*Struct*

Variant of the [`World`] where resource and component accesses take `&self`, and the responsibility to avoid
aliasing violations are given to the caller instead of being checked at compile-time by rust's unique XOR shared rule.

### Rationale
In rust, having a `&mut World` means that there are absolutely no other references to the safe world alive at the same time,
without exceptions. Not even unsafe code can change this.

But there are situations where careful shared mutable access through a type is possible and safe. For this, rust provides the [`UnsafeCell`]
escape hatch, which allows you to get a `*mut T` from a `&UnsafeCell<T>` and around which safe abstractions can be built.

Access to resources and components can be done uniquely using [`World::resource_mut`] and [`World::entity_mut`], and shared using [`World::resource`] and [`World::entity`].
These methods use lifetimes to check at compile time that no aliasing rules are being broken.

This alone is not enough to implement bevy systems where multiple systems can access *disjoint* parts of the world concurrently. For this, bevy stores all values of
resources and components (and [`ComponentTicks`]) in [`UnsafeCell`]s, and carefully validates disjoint access patterns using
APIs like [`System::initialize`](crate::system::System::initialize).

A system then can be executed using [`System::run_unsafe`](crate::system::System::run_unsafe) with a `&World` and use methods with interior mutability to access resource values.

### Example Usage

[`UnsafeWorldCell`] can be used as a building block for writing APIs that safely allow disjoint access into the world.
In the following example, the world is split into a resource access half and a component access half, where each one can
safely hand out mutable references.

```
use bevy_ecs::world::World;
use bevy_ecs::change_detection::Mut;
use bevy_ecs::resource::Resource;
use bevy_ecs::component::Mutable;
use bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell;

// INVARIANT: existence of this struct means that users of it are the only ones being able to access resources in the world
struct OnlyResourceAccessWorld<'w>(UnsafeWorldCell<'w>);
// INVARIANT: existence of this struct means that users of it are the only ones being able to access components in the world
struct OnlyComponentAccessWorld<'w>(UnsafeWorldCell<'w>);

impl<'w> OnlyResourceAccessWorld<'w> {
    fn get_resource_mut<T: Resource<Mutability = Mutable>>(&mut self) -> Option<Mut<'_, T>> {
        // SAFETY: resource access is allowed through this UnsafeWorldCell
        unsafe { self.0.get_resource_mut::<T>() }
    }
}
// impl<'w> OnlyComponentAccessWorld<'w> {
//     ...
// }

// the two `UnsafeWorldCell`s borrow from the `&mut World`, so it cannot be accessed while they are live
fn split_world_access(world: &mut World) -> (OnlyResourceAccessWorld<'_>, OnlyComponentAccessWorld<'_>) {
    let unsafe_world_cell = world.as_unsafe_world_cell();
    let resource_access = OnlyResourceAccessWorld(unsafe_world_cell);
    let component_access = OnlyComponentAccessWorld(unsafe_world_cell);
    (resource_access, component_access)
}
```

**Generic Parameters:**
- 'w

**Methods:**

- `fn into_deferred(self: Self) -> DeferredWorld<'w>` - Turn self into a [`DeferredWorld`]
- `fn as_ptr_mut(self: Self) -> *mut World` - Creates a pointer from [`UnsafeWorldCell`] that allows mutable access.
- `fn as_ptr_ref(self: Self) -> *const World` - Creates a pointer from [`UnsafeWorldCell`] that does not allow mutable access.
- `fn new_mutable_from_ptr(world: *mut World) -> Self` - Creates [`UnsafeWorldCell`] directly from a raw pointer that can be used to access
- `fn new_readonly_from_ptr(world: *const World) -> Self` - Creates a [`UnsafeWorldCell`] directly from a raw pointer that can be used to access
- `fn world_mut(self: Self) -> &'w  mut World` - Gets a mutable reference to the [`World`] this [`UnsafeWorldCell`] belongs to.
- `fn world(self: Self) -> &'w World` - Gets a reference to the [`&World`](World) this [`UnsafeWorldCell`] belongs to.
- `fn world_metadata(self: Self) -> &'w World` - Gets a reference to the [`World`] this [`UnsafeWorldCell`] belong to.
- `fn id(self: Self) -> WorldId` - Retrieves this world's unique [ID](WorldId).
- `fn entities(self: Self) -> &'w Entities` - Retrieves this world's [`Entities`] collection.
- `fn entity_allocator(self: Self) -> &'w EntityAllocator` - Retrieves this world's [`Entities`] collection.
- `fn archetypes(self: Self) -> &'w Archetypes` - Retrieves this world's [`Archetypes`] collection.
- `fn components(self: Self) -> &'w Components` - Retrieves this world's [`Components`] collection.
- `fn resource_entities(self: Self) -> &'w ResourceEntities` - Retrieves this world's resource-entity map.
- `fn removed_components(self: Self) -> &'w RemovedComponentMessages` - Retrieves this world's collection of [removed components](RemovedComponentMessages).
- `fn bundles(self: Self) -> &'w Bundles` - Retrieves this world's [`Bundles`] collection.
- `fn change_tick(self: Self) -> Tick` - Gets the current change tick of this world.
- `fn last_trigger_id(self: &Self) -> u32` - Returns the id of the last ECS event that was fired.
- `fn last_change_tick(self: Self) -> Tick` - Returns the [`Tick`] indicating the last time that [`World::clear_trackers`] was called.
- `fn increment_change_tick(self: Self) -> Tick` - Increments the world's current change tick and returns the old value.
- `fn storages(self: Self) -> &'w Storages` - Provides unchecked access to the internal data stores of the [`World`].
- `fn get_entity(self: Self, entity: Entity) -> Result<UnsafeEntityCell<'w>, EntityNotSpawnedError>` - Retrieves an [`UnsafeEntityCell`] that exposes read and write operations for the given `entity`.
- `fn get_entity_with_ticks(self: Self, entity: Entity, last_run: Tick, this_run: Tick) -> Result<UnsafeEntityCell<'w>, EntityNotSpawnedError>` - Retrieves an [`UnsafeEntityCell`] that exposes read and write operations for the given `entity`.
- `fn get_resource<R>(self: Self) -> Option<&'w R>` - Gets a reference to the resource of the given type if it exists
- `fn get_resource_ref<R>(self: Self) -> Option<Ref<'w, R>>` - Gets a reference including change detection to the resource of the given type if it exists.
- `fn get_resource_by_id(self: Self, component_id: ComponentId) -> Option<Ptr<'w>>` - Gets a pointer to the resource with the id [`ComponentId`] if it exists.
- `fn get_non_send<R>(self: Self) -> Option<&'w R>` - Gets a reference to non-send data of the given type if it exists
- `fn get_non_send_by_id(self: Self, component_id: ComponentId) -> Option<Ptr<'w>>` - Gets a pointer to `!Send` data with the id [`ComponentId`] if it exists.
- `fn get_resource_mut<R>(self: Self) -> Option<Mut<'w, R>>` - Gets a mutable reference to the resource of the given type if it exists
- `fn get_resource_mut_by_id(self: Self, component_id: ComponentId) -> Option<MutUntyped<'w>>` - Gets a pointer to the resource with the id [`ComponentId`] if it exists and is mutable.
- `fn get_resource_mut_assume_mutable<R>(self: Self) -> Option<Mut<'w, R>>` - # Safety
- `fn get_non_send_mut<R>(self: Self) -> Option<Mut<'w, R>>` - Gets a mutable reference to the non-send data of the given type if it exists
- `fn get_non_send_mut_by_id(self: Self, component_id: ComponentId) -> Option<MutUntyped<'w>>` - Gets mutable access to `!Send` data with the id [`ComponentId`] if it exists.
- `fn fallback_error_handler(self: &Self) -> ErrorHandler` - Convenience method for accessing the world's fallback error handler,

**Traits:** Sync, Copy, Send

**Trait Implementations:**

- **From**
  - `fn from(value: &'w  mut World) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'w World) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



