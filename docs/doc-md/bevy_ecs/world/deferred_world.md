**bevy_ecs > world > deferred_world**

# Module: world::deferred_world

## Contents

**Structs**

- [`DeferredWorld`](#deferredworld) - A [`World`] reference that disallows structural ECS changes.

---

## bevy_ecs::world::deferred_world::DeferredWorld

*Struct*

A [`World`] reference that disallows structural ECS changes.
This includes initializing resources, registering components or spawning entities.

This means that in order to add entities, for example, you will need to use commands instead of the world directly.

**Generic Parameters:**
- 'w

**Methods:**

- `fn reborrow(self: & mut Self) -> DeferredWorld` - Reborrow self as a new instance of [`DeferredWorld`]
- `fn commands(self: & mut Self) -> Commands` - Creates a [`Commands`] instance that pushes to the world's command queue
- `fn get_mut<T>(self: & mut Self, entity: Entity) -> Option<Mut<T>>` - Retrieves a mutable reference to the given `entity`'s [`Component`] of the given type.
- `fn get_entity_mut<F>(self: & mut Self, entities: F) -> Result<<F as >::DeferredMut, EntityMutableFetchError>` - Returns [`EntityMut`]s that expose read and write operations for the
- `fn entity_mut<F>(self: & mut Self, entities: F) -> <F as >::DeferredMut` - Returns [`EntityMut`]s that expose read and write operations for the
- `fn entities_and_commands(self: & mut Self) -> (EntityFetcher, Commands)` - Simultaneously provides access to entity data and a command queue, which
- `fn query<'s, D, F>(self: & mut Self, state: &'s  mut QueryState<D, F>) -> Query<'s, D, F>` - Returns [`Query`] for the given [`QueryState`], which is used to efficiently
- `fn resource_mut<R>(self: & mut Self) -> Mut<R>` - Gets a mutable reference to the resource of the given type
- `fn get_resource_mut<R>(self: & mut Self) -> Option<Mut<R>>` - Gets a mutable reference to the resource of the given type if it exists
- `fn non_send_mut<R>(self: & mut Self) -> Mut<R>` - Gets a mutable reference to the non-send data of the given type, if it exists.
- `fn get_non_send_mut<R>(self: & mut Self) -> Option<Mut<R>>` - Gets a mutable reference to non-send data of the given type, if it exists.
- `fn write_message<M>(self: & mut Self, message: M) -> Option<MessageId<M>>` - Writes a [`Message`].
- `fn write_message_default<E>(self: & mut Self) -> Option<MessageId<E>>` - Writes the default value of the [`Message`] of type `E`.
- `fn write_message_batch<E, impl IntoIterator<Item = E>>(self: & mut Self, events: impl Trait) -> Option<WriteBatchIds<E>>` - Writes a batch of [`Message`]s from an iterator.
- `fn get_resource_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets a pointer to the resource with the id [`ComponentId`] if it exists.
- `fn get_non_send_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets mutable access to `!Send` data with the id [`ComponentId`] if it exists.
- `fn get_mut_by_id(self: & mut Self, entity: Entity, component_id: ComponentId) -> Option<MutUntyped>` - Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
- `fn trigger_raw<'a, E>(self: & mut Self, event_key: EventKey, event: & mut E, trigger: & mut <E as >::Trigger, caller: MaybeLocation)` - Triggers all `event` observers for the given `targets`
- `fn trigger<'a, impl Event<Trigger<'a> : Default>>(self: & mut Self, event: impl Trait)` - Sends a global [`Event`] without any targets.
- `fn as_unsafe_world_cell(self: & mut Self) -> UnsafeWorldCell` - Gets an [`UnsafeWorldCell`] containing the underlying world.
- `fn into_unsafe_world_cell(self: Self) -> UnsafeWorldCell<'w>` - Gets an [`UnsafeWorldCell`] containing the underlying world.
- `fn change_tick(self: & mut Self) -> Tick` - Gets the current change tick of [`DeferredWorld`].

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'world, 'state>(_state: &'state  mut <Self as >::State, _system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, _change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **From**
  - `fn from(world: &'w  mut World) -> DeferredWorld<'w>`
- **From**
  - `fn from(world: &'w  mut DeferredWorld) -> DeferredWorld<'w>`



