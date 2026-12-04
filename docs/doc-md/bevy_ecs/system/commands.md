**bevy_ecs > system > commands**

# Module: system::commands

## Contents

**Modules**

- [`command`](#command) - Contains the definition of the [`Command`] trait,
- [`entity_command`](#entity_command) - Contains the definition of the [`EntityCommand`] trait,

**Structs**

- [`Commands`](#commands) - A [`Command`] queue to perform structural changes to the [`World`].
- [`EntityCommands`](#entitycommands) - A list of commands that will be run to modify an [`Entity`].
- [`EntityEntryCommands`](#entityentrycommands) - A wrapper around [`EntityCommands`] with convenience methods for working with a specified component type.

---

## bevy_ecs::system::commands::Commands

*Struct*

A [`Command`] queue to perform structural changes to the [`World`].

Since each command requires exclusive access to the `World`,
all queued commands are automatically applied in sequence
when the `ApplyDeferred` system runs (see [`ApplyDeferred`] documentation for more details).

Each command can be used to modify the [`World`] in arbitrary ways:
* spawning or despawning entities
* inserting components on new or existing entities
* inserting resources
* etc.

For a version of [`Commands`] that works in parallel contexts (such as
within [`Query::par_iter`](crate::system::Query::par_iter)) see
[`ParallelCommands`]

# Usage

Add `mut commands: Commands` as a function argument to your system to get a
copy of this struct that will be applied the next time a copy of [`ApplyDeferred`] runs.
Commands are almost always used as a [`SystemParam`](crate::system::SystemParam).

```
# use bevy_ecs::prelude::*;
fn my_system(mut commands: Commands) {
   // ...
}
# bevy_ecs::system::assert_is_system(my_system);
```

# Implementing

Each built-in command is implemented as a separate method, e.g. [`Commands::spawn`].
In addition to the pre-defined command methods, you can add commands with any arbitrary
behavior using [`Commands::queue`], which accepts any type implementing [`Command`].

Since closures and other functions implement this trait automatically, this allows one-shot,
anonymous custom commands.

```
# use bevy_ecs::prelude::*;
# fn foo(mut commands: Commands) {
// NOTE: type inference fails here, so annotations are required on the closure.
commands.queue(|w: &mut World| {
    // Mutate the world however you want...
});
# }
```

# Error handling

A [`Command`] can return a [`Result`](crate::error::Result),
which will be passed to an [error handler](crate::error) if the `Result` is an error.

The fallback error handler panics. It can be configured via
the [`FallbackErrorHandler`](crate::error::FallbackErrorHandler) resource.

Alternatively, you can customize the error handler for a specific command
by calling [`Commands::queue_handled`].

The [`error`](crate::error) module provides some simple error handlers for convenience.

[`ApplyDeferred`]: crate::schedule::ApplyDeferred

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn new(queue: &'s  mut CommandQueue, world: &'w World) -> Self` - Returns a new `Commands` instance from a [`CommandQueue`] and a [`World`].
- `fn new_from_entities(queue: &'s  mut CommandQueue, allocator: &'w EntityAllocator, entities: &'w Entities) -> Self` - Returns a new `Commands` instance from a [`CommandQueue`] and an [`Entities`] reference.
- `fn rebound_to<'q>(self: &Self, queue: &'q  mut CommandQueue) -> Commands<'w, 'q>` - Returns a new [`Commands`] that writes commands to the provided [`CommandQueue`] instead of the one from `self`.
- `fn reborrow(self: & mut Self) -> Commands<'w>` - Returns a [`Commands`] with a smaller lifetime.
- `fn append(self: & mut Self, other: & mut CommandQueue)` - Take all commands from `other` and append them to `self`, leaving `other` empty.
- `fn spawn_empty(self: & mut Self) -> EntityCommands` - Spawns a new empty [`Entity`] and returns its corresponding [`EntityCommands`].
- `fn spawn<T>(self: & mut Self, bundle: T) -> EntityCommands` - Spawns a new [`Entity`] with the given components
- `fn entity(self: & mut Self, entity: Entity) -> EntityCommands` - Returns the [`EntityCommands`] for the given [`Entity`].
- `fn get_entity(self: & mut Self, entity: Entity) -> Result<EntityCommands, InvalidEntityError>` - Returns the [`EntityCommands`] for the requested [`Entity`] if it is valid.
- `fn get_spawned_entity(self: & mut Self, entity: Entity) -> Result<EntityCommands, EntityNotSpawnedError>` - Returns the [`EntityCommands`] for the requested [`Entity`] if it spawned in the world *now*.
- `fn spawn_batch<I>(self: & mut Self, batch: I)` - Spawns multiple entities with the same combination of components,
- `fn despawn_all<F>(self: & mut Self)` - Despawns all entities matching the given [`QueryFilter`].
- `fn despawn_all_where<D, F, impl FnMut(D::Item<'_, '_>) -> bool + Send + 'static>(self: & mut Self, cond: impl Trait)` - Despawns all entities matching the given [`QueryFilter`] and condition.
- `fn queue<impl Command>(self: & mut Self, command: impl Trait)` - Pushes a generic [`Command`] to the command queue.
- `fn queue_handled<impl Command, impl FnOnce(BevyError, ErrorContext) + Send + 'static>(self: & mut Self, command: impl Trait, error_handler: impl Trait)` - Pushes a generic [`Command`] to the command queue.
- `fn queue_silenced<impl Command>(self: & mut Self, command: impl Trait)` - Pushes a generic [`Command`] to the queue like [`Commands::queue_handled`], but instead silently ignores any errors.
- `fn insert_batch<I, B>(self: & mut Self, batch: I)` - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- `fn insert_batch_if_new<I, B>(self: & mut Self, batch: I)` - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- `fn try_insert_batch<I, B>(self: & mut Self, batch: I)` - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- `fn try_insert_batch_if_new<I, B>(self: & mut Self, batch: I)` - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- `fn init_resource<R>(self: & mut Self)` - Inserts a [`Resource`] into the [`World`] with an inferred value.
- `fn insert_resource<R>(self: & mut Self, resource: R)` - Inserts a [`Resource`] into the [`World`] with a specific value.
- `fn insert_resource_if_neq<R>(self: & mut Self, resource: R)` - Inserts a [`Resource`] into the [`World`] with a specific value
- `fn remove_resource<R>(self: & mut Self)` - Removes a [`Resource`] from the [`World`].
- `fn run_system<impl Into<SystemId> + Send>(self: & mut Self, id: impl Trait)` - Runs the system corresponding to the given [`SystemId`].
- `fn run_system_with<I, impl Into<SystemId<I>> + Send>(self: & mut Self, id: impl Trait, input: <I as >::Inner)` - Runs the system corresponding to the given [`SystemId`] with input.
- `fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>` - Registers a system and returns its [`SystemId`] so it can later be called by
- `fn register_boxed_system<I, O>(self: & mut Self, system: BoxedSystem<I, O>) -> SystemId<I, O>` - Registers a [`BoxedSystem`] and returns its [`SystemId`] so it can later be called by
- `fn unregister_system<I, O>(self: & mut Self, system_id: SystemId<I, O>)` - Removes a system previously registered with [`Commands::register_system`]
- `fn unregister_system_cached<I, O, M, S>(self: & mut Self, system: S)` - Removes a system previously registered with one of the following:
- `fn run_system_cached<M, S>(self: & mut Self, system: S)` - Runs a cached system, registering it if necessary.
- `fn run_system_cached_with<I, M, S>(self: & mut Self, system: S, input: <I as >::Inner)` - Runs a cached system with an input, registering it if necessary.
- `fn trigger<'a, impl Event<Trigger<'a> : Default>>(self: & mut Self, event: impl Trait)` - Triggers the given [`Event`], which will run any [`Observer`]s watching for it.
- `fn trigger_with<E>(self: & mut Self, event: E, trigger: <E as >::Trigger)` - Triggers the given [`Event`] using the given [`Trigger`], which will run any [`Observer`]s watching for it.
- `fn add_observer<M, impl IntoObserver<M>>(self: & mut Self, observer: impl Trait) -> EntityCommands` - Spawns an [`Observer`](crate::observer::Observer) and returns the [`EntityCommands`] associated
- `fn write_message<M>(self: & mut Self, message: M) -> & mut Self` - Writes an arbitrary [`Message`].
- `fn run_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait)` - Runs the schedule corresponding to the given [`ScheduleLabel`].

**Traits:** Send, ReadOnlySystemParam, Sync

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_ecs::system::commands::EntityCommands

*Struct*

A list of commands that will be run to modify an [`Entity`].

# Note

Most [`Commands`] (and thereby [`EntityCommands`]) are deferred:
when you call the command, if it requires mutable access to the [`World`]
(that is, if it removes, adds, or changes something), it's not executed immediately.

Instead, the command is added to a "command queue."
The command queue is applied later
when the [`ApplyDeferred`](crate::schedule::ApplyDeferred) system runs.
Commands are executed one-by-one so that
each command can have exclusive access to the `World`.

# Fallible

Due to their deferred nature, an entity you're trying to change with an [`EntityCommand`]
can be despawned by the time the command is executed.

All deferred entity commands will check whether the entity exists at the time of execution
and will return an error if it doesn't.

# Error handling

An [`EntityCommand`] can return a [`Result`](crate::error::Result),
which will be passed to an [error handler](crate::error) if the `Result` is an error.

The fallback error handler panics. It can be configured via
the [`FallbackErrorHandler`](crate::error::FallbackErrorHandler) resource.

Alternatively, you can customize the error handler for a specific command
by calling [`EntityCommands::queue_handled`].

The [`error`](crate::error) module provides some simple error handlers for convenience.

**Generic Parameters:**
- 'a

**Methods:**

- `fn id(self: &Self) -> Entity` - Returns the [`Entity`] id of the entity.
- `fn reborrow(self: & mut Self) -> EntityCommands` - Returns an [`EntityCommands`] with a smaller lifetime.
- `fn entry<T>(self: & mut Self) -> EntityEntryCommands<T>` - Get an [`EntityEntryCommands`] for the [`Component`] `T`,
- `fn insert<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Adds a [`Bundle`] of components to the entity.
- `fn insert_if<F, impl Bundle>(self: & mut Self, bundle: impl Trait, condition: F) -> & mut Self` - Adds a [`Bundle`] of components to the entity if the predicate returns true.
- `fn insert_if_new<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Adds a [`Bundle`] of components to the entity without overwriting.
- `fn insert_if_new_and<F, impl Bundle>(self: & mut Self, bundle: impl Trait, condition: F) -> & mut Self` - Adds a [`Bundle`] of components to the entity without overwriting if the
- `fn insert_if_neq<T>(self: & mut Self, component: T) -> & mut Self` - Adds a [`Component`] to the entity if the component is different or
- `fn insert_by_id<T>(self: & mut Self, component_id: ComponentId, value: T) -> & mut Self` - Adds a dynamic [`Component`] to the entity.
- `fn try_insert_by_id<T>(self: & mut Self, component_id: ComponentId, value: T) -> & mut Self` - Adds a dynamic [`Component`] to the entity.
- `fn try_insert<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Adds a [`Bundle`] of components to the entity.
- `fn try_insert_if<F, impl Bundle>(self: & mut Self, bundle: impl Trait, condition: F) -> & mut Self` - Adds a [`Bundle`] of components to the entity if the predicate returns true.
- `fn try_insert_if_new_and<F, impl Bundle>(self: & mut Self, bundle: impl Trait, condition: F) -> & mut Self` - Adds a [`Bundle`] of components to the entity without overwriting if the
- `fn try_insert_if_new<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Adds a [`Bundle`] of components to the entity without overwriting.
- `fn remove<B>(self: & mut Self) -> & mut Self` - Removes a [`Bundle`] of components from the entity.
- `fn remove_if<B, impl FnOnce() -> bool>(self: & mut Self, condition: impl Trait) -> & mut Self` - Removes a [`Bundle`] of components from the entity if the predicate returns true.
- `fn try_remove_if<B, impl FnOnce() -> bool>(self: & mut Self, condition: impl Trait) -> & mut Self` - Removes a [`Bundle`] of components from the entity if the predicate returns true.
- `fn try_remove<B>(self: & mut Self) -> & mut Self` - Removes a [`Bundle`] of components from the entity.
- `fn remove_with_requires<B>(self: & mut Self) -> & mut Self` - Removes a [`Bundle`] of components from the entity,
- `fn remove_by_id(self: & mut Self, component_id: ComponentId) -> & mut Self` - Removes a dynamic [`Component`] from the entity if it exists.
- `fn clear(self: & mut Self) -> & mut Self` - Removes all components associated with the entity.
- `fn despawn(self: & mut Self)` - Despawns the entity.
- `fn try_despawn(self: & mut Self)` - Despawns the entity.
- `fn queue<impl EntityCommand>(self: & mut Self, command: impl Trait) -> & mut Self` - Pushes an [`EntityCommand`] to the queue,
- `fn queue_handled<impl EntityCommand, impl FnOnce(BevyError, ErrorContext) + Send + 'static>(self: & mut Self, command: impl Trait, error_handler: impl Trait) -> & mut Self` - Pushes an [`EntityCommand`] to the queue,
- `fn queue_silenced<impl EntityCommand>(self: & mut Self, command: impl Trait) -> & mut Self` - Pushes an [`EntityCommand`] to the queue, which will get executed for the current [`Entity`].
- `fn retain<B>(self: & mut Self) -> & mut Self` - Removes all components except the given [`Bundle`] from the entity.
- `fn log_components(self: & mut Self) -> & mut Self` - Logs the components of the entity at the [`info`](log::info) level.
- `fn commands(self: & mut Self) -> Commands` - Returns the underlying [`Commands`].
- `fn commands_mut(self: & mut Self) -> & mut Commands<'a, 'a>` - Returns a mutable reference to the underlying [`Commands`].
- `fn observe<M, impl IntoEntityObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self` - Creates an [`Observer`](crate::observer::Observer) watching for an [`EntityEvent`] of type `E` whose [`EntityEvent::event_target`]
- `fn clone_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(self: & mut Self, target: Entity, config: impl Trait) -> & mut Self` - Clones parts of an entity (components, observers, etc.) onto another entity,
- `fn clone_with_opt_in<impl FnOnce(&mut EntityClonerBuilder<OptIn>) + Send + Sync + 'static>(self: & mut Self, target: Entity, config: impl Trait) -> & mut Self` - Clones parts of an entity (components, observers, etc.) onto another entity,
- `fn clone_and_spawn(self: & mut Self) -> EntityCommands` - Spawns a clone of this entity and returns the [`EntityCommands`] of the clone.
- `fn clone_and_spawn_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> EntityCommands` - Spawns a clone of this entity and allows configuring cloning behavior
- `fn clone_and_spawn_with_opt_in<impl FnOnce(&mut EntityClonerBuilder<OptIn>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> EntityCommands` - Spawns a clone of this entity and allows configuring cloning behavior
- `fn clone_components<B>(self: & mut Self, target: Entity) -> & mut Self` - Clones the specified components of this entity and inserts them into another entity.
- `fn move_components<B>(self: & mut Self, target: Entity) -> & mut Self` - Moves the specified components of this entity into another entity.
- `fn trigger<'t, E, impl FnOnce(Entity) -> E>(self: & mut Self, event_fn: impl Trait) -> & mut Self` - Passes the current entity into the given function, and triggers the [`EntityEvent`] returned by that function.
- `fn with_children<impl FnOnce(&mut RelatedSpawnerCommands<ChildOf>)>(self: & mut Self, func: impl Trait) -> & mut Self` - Spawns children of this entity (with a [`ChildOf`] relationship) by taking a function that operates on a [`ChildSpawner`].
- `fn add_children(self: & mut Self, children: &[Entity]) -> & mut Self` - Adds the given children to this entity.
- `fn detach_all_children(self: & mut Self) -> & mut Self` - Removes all the parent-child relationships from this entity.
- `fn insert_children(self: & mut Self, index: usize, children: &[Entity]) -> & mut Self` - Insert children at specific index.
- `fn insert_child(self: & mut Self, index: usize, child: Entity) -> & mut Self` - Insert children at specific index.
- `fn add_child(self: & mut Self, child: Entity) -> & mut Self` - Adds the given child to this entity.
- `fn detach_children(self: & mut Self, children: &[Entity]) -> & mut Self` - Removes the parent-child relationship between this entity and the given entities.
- `fn detach_child(self: & mut Self, child: Entity) -> & mut Self` - Removes the parent-child relationship between this entity and the given entity.
- `fn replace_children(self: & mut Self, children: &[Entity]) -> & mut Self` - Replaces the children on this entity with a new list of children.
- `fn replace_children_with_difference(self: & mut Self, entities_to_unrelate: &[Entity], entities_to_relate: &[Entity], newly_related_entities: &[Entity]) -> & mut Self` - Replaces all the related entities with a new set of entities.
- `fn with_child<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Spawns the passed bundle and adds it to this entity as a child.
- `fn with_related<R, impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Spawns an entity related to this entity (with the `R` relationship) by taking a bundle
- `fn with_related_entities<R, impl FnOnce(&mut RelatedSpawnerCommands<R>)>(self: & mut Self, func: impl Trait) -> & mut Self` - Spawns entities related to this entity (with the `R` relationship) by taking a function that operates on a [`RelatedSpawner`].
- `fn add_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self` - Relates the given entities to this entity with the relation `R`.
- `fn detach_all_related<R>(self: & mut Self) -> & mut Self` - Removes the relation `R` between this entity and all its related entities.
- `fn insert_related<R>(self: & mut Self, index: usize, related: &[Entity]) -> & mut Self` - Relates the given entities to this entity with the relation `R`, starting at this particular index.
- `fn add_one_related<R>(self: & mut Self, entity: Entity) -> & mut Self` - Relates the given entity to this with the relation `R`.
- `fn remove_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self` - Removes the relation `R` between this entity and the given entities.
- `fn replace_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self` - Replaces all the related entities with the given set of new related entities.
- `fn replace_related_with_difference<R>(self: & mut Self, entities_to_unrelate: &[Entity], entities_to_relate: &[Entity], newly_related_entities: &[Entity]) -> & mut Self` - Replaces all the related entities with a new set of entities.
- `fn despawn_related<S>(self: & mut Self) -> & mut Self` - Despawns entities that relate to this one via the given [`RelationshipTarget`].
- `fn despawn_children(self: & mut Self) -> & mut Self` - Despawns the children of this entity.
- `fn insert_recursive<S, impl Bundle + Clone>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Inserts a component or bundle of components into the entity and all related entities,
- `fn remove_recursive<S, B>(self: & mut Self) -> & mut Self` - Removes a component or bundle of components of type `B` from the entity and all related entities,

**Trait Implementations:**

- **ReflectCommandExt**
  - `fn insert_reflect(self: & mut Self, component: Box<dyn PartialReflect>) -> & mut Self`
  - `fn insert_reflect_with_registry<T>(self: & mut Self, component: Box<dyn PartialReflect>) -> & mut Self`
  - `fn remove_reflect<impl Into<Cow<'static, str>>>(self: & mut Self, component_type_path: impl Trait) -> & mut Self`
  - `fn remove_reflect_with_registry<T, impl Into<Cow<'static, str>>>(self: & mut Self, component_type_path: impl Trait) -> & mut Self`



## bevy_ecs::system::commands::EntityEntryCommands

*Struct*

A wrapper around [`EntityCommands`] with convenience methods for working with a specified component type.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn and_modify<impl FnOnce(Mut<T>) + Send + Sync + 'static>(self: & mut Self, modify: impl Trait) -> & mut Self` - Modify the component `T` if it exists, using the function `modify`.
- `fn reborrow(self: & mut Self) -> EntityEntryCommands<T>` - Returns a [`EntityEntryCommands`] with a smaller lifetime.
- `fn or_insert(self: & mut Self, default: T) -> & mut Self` - [Insert](EntityCommands::insert) `default` into this entity,
- `fn or_try_insert(self: & mut Self, default: T) -> & mut Self` - [Insert](EntityCommands::insert) `default` into this entity,
- `fn or_insert_with<F>(self: & mut Self, default: F) -> & mut Self` - [Insert](EntityCommands::insert) the value returned from `default` into this entity,
- `fn or_try_insert_with<F>(self: & mut Self, default: F) -> & mut Self` - [Insert](EntityCommands::insert) the value returned from `default` into this entity,
- `fn or_default(self: & mut Self) -> & mut Self` - [Insert](EntityCommands::insert) `T::default` into this entity,
- `fn or_from_world(self: & mut Self) -> & mut Self` - [Insert](EntityCommands::insert) `T::from_world` into this entity,
- `fn entity(self: & mut Self) -> EntityCommands` - Get the [`EntityCommands`] from which the [`EntityEntryCommands`] was initiated.



## Module: command

Contains the definition of the [`Command`] trait,
as well as the blanket implementation of the trait for closures.

It also contains functions that return closures for use with
[`Commands`](crate::system::Commands).



## Module: entity_command

Contains the definition of the [`EntityCommand`] trait,
as well as the blanket implementation of the trait for closures.

It also contains functions that return closures for use with
[`EntityCommands`](crate::system::EntityCommands).



