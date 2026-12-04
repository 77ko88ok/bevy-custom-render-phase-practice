**bevy_ecs > world**

# Module: world

## Contents

**Modules**

- [`error`](#error) - Contains error types returned by bevy's schedule.
- [`reflect`](#reflect) - Provides additional functionality for [`World`] when the `bevy_reflect` feature is enabled.
- [`unsafe_world_cell`](#unsafe_world_cell) - Contains types that allow disjoint mutable access to a [`World`].

**Structs**

- [`World`](#world) - Stores and exposes operations on [entities](Entity), [components](Component), resources,

**Traits**

- [`FromWorld`](#fromworld) - Creates an instance of the type this trait is implemented for

---

## bevy_ecs::world::FromWorld

*Trait*

Creates an instance of the type this trait is implemented for
using data from the supplied [`World`].

This can be helpful for complex initialization or context-aware defaults.

[`FromWorld`] is automatically implemented for any type implementing [`Default`]
and may also be derived for:
- any struct whose fields all implement `FromWorld`
- any enum where one variant has the attribute `#[from_world]`

```rs

#[derive(Default)]
struct A;

#[derive(Default)]
struct B(Option<u32>)

struct C;

impl FromWorld for C {
    fn from_world(_world: &mut World) -> Self {
        Self
    }
}

#[derive(FromWorld)]
struct D(A, B, C);

#[derive(FromWorld)]
enum E {
    #[from_world]
    F,
    G
}
```

**Methods:**

- `from_world`: Creates `Self` using data from the given [`World`].



## bevy_ecs::world::World

*Struct*

Stores and exposes operations on [entities](Entity), [components](Component), resources,
and their associated metadata.

Each [`Entity`] has a set of unique components, based on their type.
Entity components can be created, updated, removed, and queried using a given [`World`].

For complex access patterns involving [`SystemParam`](crate::system::SystemParam),
consider using [`SystemState`](crate::system::SystemState).

To mutate different parts of the world simultaneously,
use [`World::resource_scope`] or [`SystemState`](crate::system::SystemState).

## Resources

Worlds can also store [`Resource`]s,
which are unique instances of a given type that belong to a specific unique Entity.
There are also *non send resources*, which can only be accessed on the main thread.
These are stored outside of the ECS.
See [`Resource`] for usage.

**Methods:**

- `fn add_observer<M, impl IntoObserver<M>>(self: & mut Self, observer: impl Trait) -> EntityWorldMut` - Spawns a "global" [`Observer`] which will watch for the given event.
- `fn trigger<'a, E>(self: & mut Self, event: E)` - Triggers the given [`Event`], which will run any [`Observer`]s watching for it.
- `fn trigger_with<'a, E>(self: & mut Self, event: E, trigger: <E as >::Trigger)` - Triggers the given [`Event`] using the given [`Trigger`](crate::event::Trigger), which will run any [`Observer`]s watching for it.
- `fn trigger_ref<'a, E>(self: & mut Self, event: & mut E)` - Triggers the given mutable [`Event`] reference, which will run any [`Observer`]s watching for it.
- `fn trigger_ref_with<'a, E>(self: & mut Self, event: & mut E, trigger: & mut <E as >::Trigger)` - Triggers the given mutable [`Event`] reference using the given mutable [`Trigger`](crate::event::Trigger) reference, which
- `fn trigger_dynamic(self: & mut Self, event_key: crate::event::EventKey, event_data: bevy_ptr::PtrMut, trigger_data: bevy_ptr::PtrMut)` - Triggers global [`Observer`]s for `event_key` with untyped event and
- `fn trigger_dynamic_targets(self: & mut Self, event_key: crate::event::EventKey, entity: Entity, event_data: bevy_ptr::PtrMut, trigger_data: bevy_ptr::PtrMut)` - Triggers [`Observer`]s for `event_key` targeting `entity`, with untyped
- `fn trigger_dynamic_targets_components(self: & mut Self, event_key: crate::event::EventKey, entity: Entity, components: &[crate::component::ComponentId], event_data: bevy_ptr::PtrMut, trigger_data: bevy_ptr::PtrMut)` - Triggers [`Observer`]s for `event_key` targeting `entity` and
- `fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>` - Registers a system and returns a [`SystemId`] so it can later be called by [`World::run_system`].
- `fn register_boxed_system<I, O>(self: & mut Self, system: BoxedSystem<I, O>) -> SystemId<I, O>` - Similar to [`Self::register_system`], but allows passing in a [`BoxedSystem`].
- `fn register_tracked_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemHandle<I, O>` - Registers a system and returns a tracked [`SystemHandle`] so it can later
- `fn register_tracked_boxed_system<I, O>(self: & mut Self, system: BoxedSystem<I, O>) -> SystemHandle<I, O>` - Similar to [`Self::register_tracked_system`], but allows passing in a
- `fn unregister_system<I, O>(self: & mut Self, id: SystemId<I, O>) -> Result<RemovedSystem<I, O>, RegisteredSystemError<I, O>>` - Removes a registered system and returns the system, if it exists.
- `fn run_system<O, impl Into<SystemId<(), O>>>(self: & mut Self, id: impl Trait) -> Result<O, RegisteredSystemError<(), O>>` - Run stored systems by their [`SystemId`].
- `fn run_system_with<I, O, impl Into<SystemId<I, O>>>(self: & mut Self, id: impl Trait, input: <I as >::Inner) -> Result<O, RegisteredSystemError<I, O>>` - Run a stored chained system by its [`SystemId`], providing an input value.
- `fn register_system_cached<I, O, M, S>(self: & mut Self, system: S) -> SystemId<I, O>` - Registers a system or returns its cached [`SystemId`].
- `fn unregister_system_cached<I, O, M, S>(self: & mut Self, _system: S) -> Result<RemovedSystem<I, O>, RegisteredSystemError<I, O>>` - Removes a cached system and its [`CachedSystemId`] resource.
- `fn run_system_cached<O, M, S>(self: & mut Self, system: S) -> Result<O, RegisteredSystemError<(), O>>` - Runs a cached system, registering it if necessary.
- `fn run_system_cached_with<I, O, M, S>(self: & mut Self, system: S, input: <I as >::Inner) -> Result<O, RegisteredSystemError<I, O>>` - Runs a cached system with an input, registering it if necessary.
- `fn new() -> World` - Creates a new empty [`World`].
- `fn id(self: &Self) -> WorldId` - Retrieves this [`World`]'s unique ID
- `fn as_unsafe_world_cell(self: & mut Self) -> UnsafeWorldCell` - Creates a new [`UnsafeWorldCell`] view with complete read+write access.
- `fn as_unsafe_world_cell_readonly(self: &Self) -> UnsafeWorldCell` - Creates a new [`UnsafeWorldCell`] view with only read access to everything.
- `fn entities(self: &Self) -> &Entities` - Retrieves this world's [`Entities`] collection.
- `fn entity_allocator(self: &Self) -> &EntityAllocator` - Retrieves this world's [`EntityAllocator`] collection.
- `fn entity_allocator_mut(self: & mut Self) -> & mut EntityAllocator` - Retrieves this world's [`EntityAllocator`] collection mutably.
- `fn entities_mut(self: & mut Self) -> & mut Entities` - Retrieves this world's [`Entities`] collection mutably.
- `fn entity_count(self: &Self) -> u32` - Retrieves the number of [`Entities`] in the world.
- `fn archetypes(self: &Self) -> &Archetypes` - Retrieves this world's [`Archetypes`] collection.
- `fn components(self: &Self) -> &Components` - Retrieves this world's [`Components`] collection.
- `fn resource_entities(self: &Self) -> &ResourceEntities` - Retrieves this world's [`ResourceEntities`].
- `fn components_queue(self: &Self) -> ComponentsQueuedRegistrator` - Prepares a [`ComponentsQueuedRegistrator`] for the world.
- `fn components_registrator(self: & mut Self) -> ComponentsRegistrator` - Prepares a [`ComponentsRegistrator`] for the world.
- `fn storages(self: &Self) -> &Storages` - Retrieves this world's [`Storages`] collection.
- `fn bundles(self: &Self) -> &Bundles` - Retrieves this world's [`Bundles`] collection.
- `fn removed_components(self: &Self) -> &RemovedComponentMessages` - Retrieves this world's [`RemovedComponentMessages`] collection
- `fn observers(self: &Self) -> &Observers` - Retrieves this world's [`Observers`] list
- `fn commands(self: & mut Self) -> Commands` - Creates a new [`Commands`] instance that writes to the world's command queue
- `fn register_component<T>(self: & mut Self) -> ComponentId` - Registers a new [`Component`] type and returns the [`ComponentId`] created for it.
- `fn register_disabling_component<C>(self: & mut Self)` - Registers a component type as "disabling",
- `fn register_component_hooks<T>(self: & mut Self) -> & mut ComponentHooks` - Returns a mutable reference to the [`ComponentHooks`] for a [`Component`] type.
- `fn register_component_hooks_by_id(self: & mut Self, id: ComponentId) -> Option<& mut ComponentHooks>` - Returns a mutable reference to the [`ComponentHooks`] for a [`Component`] with the given id if it exists.
- `fn register_required_components<T, R>(self: & mut Self)` - Registers the given component `R` as a [required component] for `T`.
- `fn register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait)` - Registers the given component `R` as a [required component] for `T`.
- `fn try_register_required_components<T, R>(self: & mut Self) -> Result<(), RequiredComponentsError>` - Tries to register the given component `R` as a [required component] for `T`.
- `fn try_register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait) -> Result<(), RequiredComponentsError>` - Tries to register the given component `R` as a [required component] for `T`.
- `fn get_required_components<C>(self: &Self) -> Option<&RequiredComponents>` - Retrieves the [required components](RequiredComponents) for the given component type, if it exists.
- `fn get_required_components_by_id(self: &Self, id: ComponentId) -> Option<&RequiredComponents>` - Retrieves the [required components](RequiredComponents) for the component of the given [`ComponentId`], if it exists.
- `fn register_component_with_descriptor(self: & mut Self, descriptor: ComponentDescriptor) -> ComponentId` - Registers a new [`Component`] type and returns the [`ComponentId`] created for it.
- `fn component_id<T>(self: &Self) -> Option<ComponentId>` - Returns the [`ComponentId`] of the given [`Component`] type `T`.
- `fn entity<F>(self: &Self, entities: F) -> <F as >::Ref` - Returns [`EntityRef`]s that expose read-only operations for the given
- `fn entity_mut<F>(self: & mut Self, entities: F) -> <F as >::Mut` - Returns [`EntityMut`]s that expose read and write operations for the
- `fn inspect_entity(self: &Self, entity: Entity) -> Result<impl Trait, EntityNotSpawnedError>` - Returns the components of an [`Entity`] through [`ComponentInfo`].
- `fn get_entity<F>(self: &Self, entities: F) -> Result<<F as >::Ref, EntityNotSpawnedError>` - Returns [`EntityRef`]s that expose read-only operations for the given
- `fn get_entity_mut<F>(self: & mut Self, entities: F) -> Result<<F as >::Mut, EntityMutableFetchError>` - Returns [`EntityMut`]s that expose read and write operations for the
- `fn iter_entities(self: &Self) -> impl Trait` - Returns an [`Entity`] iterator of current entities.
- `fn entities_and_commands(self: & mut Self) -> (EntityFetcher, Commands)` - Simultaneously provides access to entity data and a command queue, which
- `fn spawn_at<B>(self: & mut Self, entity: Entity, bundle: B) -> Result<EntityWorldMut, SpawnError>` - Spawns the bundle on the valid but not spawned entity.
- `fn spawn_empty_at(self: & mut Self, entity: Entity) -> Result<EntityWorldMut, SpawnError>` - A faster version of [`spawn_at`](Self::spawn_at) for the empty bundle.
- `fn spawn<B>(self: & mut Self, bundle: B) -> EntityWorldMut` - Spawns a new [`Entity`] with a given [`Bundle`] of [components](`Component`) and returns
- `fn spawn_empty(self: & mut Self) -> EntityWorldMut` - Spawns a new [`Entity`] and returns a corresponding [`EntityWorldMut`], which can be used
- `fn spawn_batch<I>(self: & mut Self, iter: I) -> SpawnBatchIter<<I as >::IntoIter>` - Spawns a batch of entities with the same component [`Bundle`] type. Takes a given
- `fn get<T>(self: &Self, entity: Entity) -> Option<&T>` - Retrieves a reference to the given `entity`'s [`Component`] of the given type.
- `fn get_mut<T>(self: & mut Self, entity: Entity) -> Option<Mut<T>>` - Retrieves a mutable reference to the given `entity`'s [`Component`] of the given type.
- `fn modify_component<T, R, impl FnOnce(&mut T) -> R>(self: & mut Self, entity: Entity, f: impl Trait) -> Result<Option<R>, EntityMutableFetchError>` - Temporarily removes a [`Component`] `T` from the provided [`Entity`] and
- `fn modify_component_by_id<R, impl for<'a> FnOnce(MutUntyped<'a>) -> R>(self: & mut Self, entity: Entity, component_id: ComponentId, f: impl Trait) -> Result<Option<R>, EntityMutableFetchError>` - Temporarily removes a [`Component`] identified by the provided
- `fn modify_resource<R, S, impl FnOnce(&mut R) -> S>(self: & mut Self, f: impl Trait) -> Result<Option<S>, EntityMutableFetchError>` - Temporarily removes a [`Resource`] `R` and
- `fn modify_resource_by_id<S, impl for<'a> FnOnce(MutUntyped<'a>) -> S>(self: & mut Self, component_id: ComponentId, f: impl Trait) -> Result<Option<S>, EntityMutableFetchError>` - Temporarily removes a [`Resource`] identified by the provided
- `fn despawn(self: & mut Self, entity: Entity) -> bool` - Despawns the given [`Entity`], if it exists.
- `fn try_despawn(self: & mut Self, entity: Entity) -> Result<(), EntityDespawnError>` - Despawns the given `entity`, if it exists. This will also remove all of the entity's
- `fn despawn_no_free(self: & mut Self, entity: Entity) -> Option<Entity>` - Performs [`try_despawn_no_free`](Self::try_despawn_no_free), warning on errors.
- `fn try_despawn_no_free(self: & mut Self, entity: Entity) -> Result<Entity, EntityDespawnError>` - Despawns the given `entity`, if it exists.
- `fn despawn_all<F>(self: & mut Self)` - [`Despawns`](Self::despawn) all entities matching the [`QueryFilter`].
- `fn despawn_all_where<D, F, impl FnMut(D::Item<'_, '_>) -> bool>(self: & mut Self, cond: impl Trait)` - [`Despawns`](Self::despawn) all entities matching a specific [`QueryFilter`] and condition.
- `fn clear_trackers(self: & mut Self)` - Clears the internal component tracker state.
- `fn query<D>(self: & mut Self) -> QueryState<D, ()>` - Returns [`QueryState`] for the given [`QueryData`], which is used to efficiently
- `fn query_filtered<D, F>(self: & mut Self) -> QueryState<D, F>` - Returns [`QueryState`] for the given filtered [`QueryData`], which is used to efficiently
- `fn try_query<D>(self: &Self) -> Option<QueryState<D, ()>>` - Returns [`QueryState`] for the given [`QueryData`], which is used to efficiently
- `fn try_query_filtered<D, F>(self: &Self) -> Option<QueryState<D, F>>` - Returns [`QueryState`] for the given filtered [`QueryData`], which is used to efficiently
- `fn removed<T>(self: &Self) -> impl Trait` - Returns an iterator of entities that had components of type `T` removed
- `fn removed_with_id(self: &Self, component_id: ComponentId) -> impl Trait` - Returns an iterator of entities that had components with the given `component_id` removed
- `fn register_non_send_with_descriptor(self: & mut Self, descriptor: ComponentDescriptor) -> ComponentId` - Registers a new non-send resource type and returns the [`ComponentId`] created for it.
- `fn init_resource<R>(self: & mut Self) -> ComponentId` - Initializes a new resource and returns the [`ComponentId`] created for it.
- `fn insert_resource<R>(self: & mut Self, value: R)` - Inserts a new resource with the given `value`.
- `fn init_non_send<R>(self: & mut Self) -> ComponentId` - Initializes new non-send data and returns the [`ComponentId`] created for it.
- `fn insert_non_send<R>(self: & mut Self, value: R)` - Inserts new non-send data with the given `value`.
- `fn remove_resource<R>(self: & mut Self) -> Option<R>` - Removes the resource of a given type and returns it, if it exists. Otherwise returns `None`.
- `fn remove_non_send<R>(self: & mut Self) -> Option<R>` - Removes `!Send` data from the world and returns it, if present.
- `fn contains_resource<R>(self: &Self) -> bool` - Returns `true` if a resource of type `R` exists. Otherwise returns `false`.
- `fn contains_resource_by_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if a resource with provided `component_id` exists. Otherwise returns `false`.
- `fn contains_non_send<R>(self: &Self) -> bool` - Returns `true` if `!Send` data of type `R` exists. Otherwise returns `false`.
- `fn contains_non_send_by_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if `!Send` data with `component_id` exists. Otherwise returns `false`.
- `fn is_resource_added<R>(self: &Self) -> bool` - Returns `true` if a resource of type `R` exists and was added since the world's
- `fn is_resource_added_by_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if a resource with id `component_id` exists and was added since the world's
- `fn is_resource_changed<R>(self: &Self) -> bool` - Returns `true` if a resource of type `R` exists and was modified since the world's
- `fn is_resource_changed_by_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if a resource with id `component_id` exists and was modified since the world's
- `fn get_resource_change_ticks<R>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given resource.
- `fn get_resource_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`].
- `fn resource<R>(self: &Self) -> &R` - Gets a reference to the resource of the given type
- `fn resource_ref<R>(self: &Self) -> Ref<R>` - Gets a reference to the resource of the given type
- `fn resource_mut<R>(self: & mut Self) -> Mut<R>` - Gets a mutable reference to the resource of the given type
- `fn get_resource<R>(self: &Self) -> Option<&R>` - Gets a reference to the resource of the given type if it exists
- `fn get_resource_ref<R>(self: &Self) -> Option<Ref<R>>` - Gets a reference including change detection to the resource of the given type if it exists.
- `fn get_resource_mut<R>(self: & mut Self) -> Option<Mut<R>>` - Gets a mutable reference to the resource of the given type if it exists
- `fn get_resource_or_insert_with<R, impl FnOnce() -> R>(self: & mut Self, func: impl Trait) -> Mut<R>` - Gets a mutable reference to the resource of type `T` if it exists,
- `fn get_resource_or_init<R>(self: & mut Self) -> Mut<R>` - Gets a mutable reference to the resource of type `T` if it exists,
- `fn resource_entity<R>(self: &Self) -> Option<Entity>` - Retrieves the [`Entity`] associated with the resource of type `R`, if it exists.
- `fn non_send<R>(self: &Self) -> &R` - Gets an immutable reference to the non-send data of the given type, if it exists.
- `fn non_send_mut<R>(self: & mut Self) -> Mut<R>` - Gets a mutable reference to the non-send data of the given type, if it exists.
- `fn get_non_send<R>(self: &Self) -> Option<&R>` - Gets a reference to the non-send data of the given type, if it exists.
- `fn get_non_send_mut<R>(self: & mut Self) -> Option<Mut<R>>` - Gets a mutable reference to the non-send data of the given type, if it exists.
- `fn insert_batch<I, B>(self: & mut Self, batch: I)` - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- `fn insert_batch_if_new<I, B>(self: & mut Self, batch: I)` - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- `fn try_insert_batch<I, B>(self: & mut Self, batch: I) -> Result<(), TryInsertBatchError>` - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- `fn try_insert_batch_if_new<I, B>(self: & mut Self, batch: I) -> Result<(), TryInsertBatchError>` - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- `fn resource_scope<R, U, impl FnOnce(&mut World, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> U` - Temporarily removes the requested resource from this [`World`], runs custom user code,
- `fn try_resource_scope<R, U, impl FnOnce(&mut World, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> Option<U>` - Temporarily removes the requested resource from this [`World`] if it exists, runs custom user code,
- `fn write_message<M>(self: & mut Self, message: M) -> Option<MessageId<M>>` - Writes a [`Message`].
- `fn write_message_default<M>(self: & mut Self) -> Option<MessageId<M>>` - Writes the default value of the [`Message`] of type `M`.
- `fn write_message_batch<M, impl IntoIterator<Item = M>>(self: & mut Self, messages: impl Trait) -> Option<WriteBatchIds<M>>` - Writes a batch of [`Message`]s from an iterator.
- `fn insert_resource_by_id(self: & mut Self, component_id: ComponentId, value: OwningPtr, caller: MaybeLocation)` - Inserts a new resource with the given `value`. Will replace the value if it already existed.
- `fn insert_non_send_by_id(self: & mut Self, component_id: ComponentId, value: OwningPtr, caller: MaybeLocation)` - Inserts new `!Send` data with the given `value`. Will replace the value if it already
- `fn flush(self: & mut Self)` - Flushes queued entities and commands.
- `fn increment_change_tick(self: & mut Self) -> Tick` - Increments the world's current change tick and returns the old value.
- `fn read_change_tick(self: &Self) -> Tick` - Reads the current change tick of this world.
- `fn change_tick(self: & mut Self) -> Tick` - Reads the current change tick of this world.
- `fn last_change_tick(self: &Self) -> Tick` - When called from within an exclusive system (a [`System`] that takes `&mut World` as its first
- `fn last_change_tick_scope<T, impl FnOnce(&mut World) -> T>(self: & mut Self, last_change_tick: Tick, f: impl Trait) -> T` - Sets [`World::last_change_tick()`] to the specified value during a scope.
- `fn check_change_ticks(self: & mut Self) -> Option<CheckChangeTicks>` - Iterates all component change ticks and clamps any older than [`MAX_CHANGE_AGE`](crate::change_detection::MAX_CHANGE_AGE).
- `fn clear_all(self: & mut Self)` - Clears all entities, resources, and non-send data.
- `fn clear_entities(self: & mut Self)` - Despawns all entities in this [`World`].
- `fn clear_resources(self: & mut Self)` - Clears all resources in this [`World`].
- `fn clear_non_send(self: & mut Self)` - Clears all non-send data in this [`World`].
- `fn register_bundle<B>(self: & mut Self) -> &BundleInfo` - Registers all of the components in the given [`Bundle`] and returns both the component
- `fn register_dynamic_bundle(self: & mut Self, component_ids: &[ComponentId]) -> &BundleInfo` - Registers the given [`ComponentId`]s as a dynamic bundle and returns both the required component ids and the bundle id.
- `fn fallback_error_handler(self: &Self) -> ErrorHandler` - Convenience method for accessing the world's fallback error handler,
- `fn get_resource_by_id(self: &Self, component_id: ComponentId) -> Option<Ptr>` - Gets a pointer to the resource with the id [`ComponentId`] if it exists.
- `fn get_resource_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets a pointer to the resource with the id [`ComponentId`] if it exists and is mutable.
- `fn iter_resources(self: &Self) -> impl Trait` - Iterates over all resources in the world.
- `fn iter_resources_mut(self: & mut Self) -> impl Trait` - Mutably iterates over all resources in the world.
- `fn get_non_send_by_id(self: &Self, component_id: ComponentId) -> Option<Ptr>` - Gets a pointer to `!Send` data with the id [`ComponentId`] if it exists.
- `fn get_non_send_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets mutable access to `!Send` data with the id [`ComponentId`] if it exists.
- `fn remove_resource_by_id(self: & mut Self, component_id: ComponentId) -> bool` - Removes the resource of a given type, if it exists.
- `fn remove_non_send_by_id(self: & mut Self, component_id: ComponentId) -> Option<()>` - Removes the non-send data of a given type, if it exists. Otherwise returns `None`.
- `fn get_by_id(self: &Self, entity: Entity, component_id: ComponentId) -> Option<Ptr>` - Retrieves an immutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
- `fn get_mut_by_id(self: & mut Self, entity: Entity, component_id: ComponentId) -> Option<MutUntyped>` - Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
- `fn register_event_key<E>(self: & mut Self) -> EventKey` - Generates the [`EventKey`] for this event type.
- `fn event_key<E>(self: &Self) -> Option<EventKey>` - Fetches the [`EventKey`] for this event type,
- `fn get_reflect(self: &Self, entity: Entity, type_id: TypeId) -> Result<&dyn Reflect, GetComponentReflectError>` - Retrieves a reference to the given `entity`'s [`Component`] of the given `type_id` using
- `fn get_reflect_mut(self: & mut Self, entity: Entity, type_id: TypeId) -> Result<Mut<dyn Reflect>, GetComponentReflectError>` - Retrieves a mutable reference to the given `entity`'s [`Component`] of the given `type_id` using
- `fn insert_reflect_resource(self: & mut Self, resource_id: ComponentId, reflected_resource: Box<dyn PartialReflect>)` - Inserts a reflected resource into the world. If the resource already exists, it is overwritten.
- `fn add_schedule(self: & mut Self, schedule: Schedule)` - Adds the specified [`Schedule`] to the world.
- `fn try_schedule_scope<R, impl ScheduleLabel, impl FnOnce(&mut World, &mut Schedule) -> R>(self: & mut Self, label: impl Trait, f: impl Trait) -> Result<R, TryRunScheduleError>` - Temporarily removes the schedule associated with `label` from the world,
- `fn schedule_scope<R, impl ScheduleLabel, impl FnOnce(&mut World, &mut Schedule) -> R>(self: & mut Self, label: impl Trait, f: impl Trait) -> R` - Temporarily removes the schedule associated with `label` from the world,
- `fn try_run_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Result<(), TryRunScheduleError>` - Attempts to run the [`Schedule`] associated with the `label` a single time,
- `fn run_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait)` - Runs the [`Schedule`] associated with the `label` a single time.
- `fn allow_ambiguous_component<T>(self: & mut Self)` - Ignore system order ambiguities caused by conflicts on [`Component`]s of type `T`.
- `fn allow_ambiguous_resource<T>(self: & mut Self)` - Ignore system order ambiguities caused by conflicts on [`Resource`]s of type `T`.

**Traits:** Send, Sync

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## Module: error

Contains error types returned by bevy's schedule.



## Module: reflect

Provides additional functionality for [`World`] when the `bevy_reflect` feature is enabled.



## Module: unsafe_world_cell

Contains types that allow disjoint mutable access to a [`World`].



