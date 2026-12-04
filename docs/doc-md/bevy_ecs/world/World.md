**bevy_ecs > world > World**

# Module: world::World

## Contents

**Functions**

- [`add_observer`](#add_observer) - Spawns a "global" [`Observer`] which will watch for the given event.
- [`archetypes`](#archetypes) - Retrieves this world's [`Archetypes`] collection.
- [`as_unsafe_world_cell`](#as_unsafe_world_cell) - Creates a new [`UnsafeWorldCell`] view with complete read+write access.
- [`as_unsafe_world_cell_readonly`](#as_unsafe_world_cell_readonly) - Creates a new [`UnsafeWorldCell`] view with only read access to everything.
- [`change_tick`](#change_tick) - Reads the current change tick of this world.
- [`check_change_ticks`](#check_change_ticks) - Iterates all component change ticks and clamps any older than [`MAX_CHANGE_AGE`](crate::change_detection::MAX_CHANGE_AGE).
- [`clear_all`](#clear_all) - Clears all entities, resources, and non-send data.
- [`clear_resources`](#clear_resources) - Clears all resources in this [`World`].
- [`clear_trackers`](#clear_trackers) - Clears the internal component tracker state.
- [`component_id`](#component_id) - Returns the [`ComponentId`] of the given [`Component`] type `T`.
- [`components`](#components) - Retrieves this world's [`Components`] collection.
- [`despawn`](#despawn) - Despawns the given [`Entity`], if it exists.
- [`despawn_no_free`](#despawn_no_free) - Performs [`try_despawn_no_free`](Self::try_despawn_no_free), warning on errors.
- [`entities_and_commands`](#entities_and_commands) - Simultaneously provides access to entity data and a command queue, which
- [`entity`](#entity) - Returns [`EntityRef`]s that expose read-only operations for the given
- [`entity_mut`](#entity_mut) - Returns [`EntityMut`]s that expose read and write operations for the
- [`event_key`](#event_key) - Fetches the [`EventKey`] for this event type,
- [`flush`](#flush) - Flushes queued entities and commands.
- [`get_entity`](#get_entity) - Returns [`EntityRef`]s that expose read-only operations for the given
- [`get_entity_mut`](#get_entity_mut) - Returns [`EntityMut`]s that expose read and write operations for the
- [`get_mut`](#get_mut) - Retrieves a mutable reference to the given `entity`'s [`Component`] of the given type.
- [`get_mut_by_id`](#get_mut_by_id) - Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
- [`get_non_send`](#get_non_send) - Gets a reference to the non-send data of the given type, if it exists.
- [`get_non_send_mut`](#get_non_send_mut) - Gets a mutable reference to the non-send data of the given type, if it exists.
- [`get_reflect`](#get_reflect) - Retrieves a reference to the given `entity`'s [`Component`] of the given `type_id` using
- [`get_reflect_mut`](#get_reflect_mut) - Retrieves a mutable reference to the given `entity`'s [`Component`] of the given `type_id` using
- [`get_resource`](#get_resource) - Gets a reference to the resource of the given type if it exists
- [`get_resource_change_ticks`](#get_resource_change_ticks) - Retrieves the change ticks for the given resource.
- [`get_resource_mut`](#get_resource_mut) - Gets a mutable reference to the resource of the given type if it exists
- [`get_resource_mut_by_id`](#get_resource_mut_by_id) - Gets a pointer to the resource with the id [`ComponentId`] if it exists and is mutable.
- [`get_resource_or_insert_with`](#get_resource_or_insert_with) - Gets a mutable reference to the resource of type `T` if it exists,
- [`get_resource_ref`](#get_resource_ref) - Gets a reference including change detection to the resource of the given type if it exists.
- [`init_resource`](#init_resource) - Initializes a new resource and returns the [`ComponentId`] created for it.
- [`insert_batch`](#insert_batch) - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- [`insert_batch_if_new`](#insert_batch_if_new) - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- [`insert_non_send`](#insert_non_send) - Inserts new non-send data with the given `value`.
- [`insert_non_send_by_id`](#insert_non_send_by_id) - Inserts new `!Send` data with the given `value`. Will replace the value if it already
- [`insert_resource`](#insert_resource) - Inserts a new resource with the given `value`.
- [`last_change_tick`](#last_change_tick) - When called from within an exclusive system (a [`System`] that takes `&mut World` as its first
- [`modify_component`](#modify_component) - Temporarily removes a [`Component`] `T` from the provided [`Entity`] and
- [`modify_resource`](#modify_resource) - Temporarily removes a [`Resource`] `R` and
- [`observers`](#observers) - Retrieves this world's [`Observers`] list
- [`query`](#query) - Returns [`QueryState`] for the given [`QueryData`], which is used to efficiently
- [`read_change_tick`](#read_change_tick) - Reads the current change tick of this world.
- [`register_bundle`](#register_bundle) - Registers all of the components in the given [`Bundle`] and returns both the component
- [`register_component`](#register_component) - Registers a new [`Component`] type and returns the [`ComponentId`] created for it.
- [`register_component_hooks`](#register_component_hooks) - Returns a mutable reference to the [`ComponentHooks`] for a [`Component`] type.
- [`register_component_with_descriptor`](#register_component_with_descriptor) - Registers a new [`Component`] type and returns the [`ComponentId`] created for it.
- [`register_required_components`](#register_required_components) - Registers the given component `R` as a [required component] for `T`.
- [`register_required_components_with`](#register_required_components_with) - Registers the given component `R` as a [required component] for `T`.
- [`register_system`](#register_system) - Registers a system and returns a [`SystemId`] so it can later be called by [`World::run_system`].
- [`register_system_cached`](#register_system_cached) - Registers a system or returns its cached [`SystemId`].
- [`register_tracked_boxed_system`](#register_tracked_boxed_system) - Similar to [`Self::register_tracked_system`], but allows passing in a
- [`register_tracked_system`](#register_tracked_system) - Registers a system and returns a tracked [`SystemHandle`] so it can later
- [`remove_non_send`](#remove_non_send) - Removes `!Send` data from the world and returns it, if present.
- [`remove_resource`](#remove_resource) - Removes the resource of a given type and returns it, if it exists. Otherwise returns `None`.
- [`resource`](#resource) - Gets a reference to the resource of the given type
- [`resource_mut`](#resource_mut) - Gets a mutable reference to the resource of the given type
- [`resource_scope`](#resource_scope) - Temporarily removes the requested resource from this [`World`], runs custom user code,
- [`run_schedule`](#run_schedule) - Runs the [`Schedule`] associated with the `label` a single time.
- [`run_system`](#run_system) - Run stored systems by their [`SystemId`].
- [`run_system_cached`](#run_system_cached) - Runs a cached system, registering it if necessary.
- [`run_system_cached_with`](#run_system_cached_with) - Runs a cached system with an input, registering it if necessary.
- [`run_system_with`](#run_system_with) - Run a stored chained system by its [`SystemId`], providing an input value.
- [`schedule_scope`](#schedule_scope) - Temporarily removes the schedule associated with `label` from the world,
- [`spawn`](#spawn) - Spawns a new [`Entity`] with a given [`Bundle`] of [components](`Component`) and returns
- [`spawn_at`](#spawn_at) - Spawns the bundle on the valid but not spawned entity.
- [`spawn_batch`](#spawn_batch) - Spawns a batch of entities with the same component [`Bundle`] type. Takes a given
- [`spawn_empty`](#spawn_empty) - Spawns a new [`Entity`] and returns a corresponding [`EntityWorldMut`], which can be used
- [`storages`](#storages) - Retrieves this world's [`Storages`] collection.
- [`trigger`](#trigger) - Triggers the given [`Event`], which will run any [`Observer`]s watching for it.
- [`trigger_dynamic_targets`](#trigger_dynamic_targets) - Triggers [`Observer`]s for `event_key` targeting `entity`, with untyped
- [`trigger_ref`](#trigger_ref) - Triggers the given mutable [`Event`] reference, which will run any [`Observer`]s watching for it.
- [`try_despawn_no_free`](#try_despawn_no_free) - Despawns the given `entity`, if it exists.
- [`try_insert_batch`](#try_insert_batch) - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- [`try_insert_batch_if_new`](#try_insert_batch_if_new) - For a given batch of ([`Entity`], [`Bundle`]) pairs,
- [`try_register_required_components`](#try_register_required_components) - Tries to register the given component `R` as a [required component] for `T`.
- [`try_register_required_components_with`](#try_register_required_components_with) - Tries to register the given component `R` as a [required component] for `T`.
- [`try_resource_scope`](#try_resource_scope) - Temporarily removes the requested resource from this [`World`] if it exists, runs custom user code,
- [`try_run_schedule`](#try_run_schedule) - Attempts to run the [`Schedule`] associated with the `label` a single time,
- [`unregister_system`](#unregister_system) - Removes a registered system and returns the system, if it exists.
- [`unregister_system_cached`](#unregister_system_cached) - Removes a cached system and its [`CachedSystemId`] resource.
- [`write_message`](#write_message) - Writes a [`Message`].

---

## bevy_ecs::world::World::add_observer

*Function*

Spawns a "global" [`Observer`] which will watch for the given event.
Returns its [`Entity`] as a [`EntityWorldMut`].

`system` can be any system whose first parameter is [`On`].

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

# let mut world = World::new();
world.add_observer(|_: On<Add<A>>| {
    // ...
});
world.add_observer(|_: On<Remove<A>>| {
    // ...
});
```

**Calling [`observe`](EntityWorldMut::observe) on the returned
[`EntityWorldMut`] will observe the observer itself, which you very
likely do not want.**

# Panics

Panics if the given system is an exclusive system.

```rust
fn add_observer<M, impl IntoObserver<M>>(self: & mut Self, observer: impl Trait) -> EntityWorldMut
```



## bevy_ecs::world::World::archetypes

*Function*

Retrieves this world's [`Archetypes`] collection.

```rust
fn archetypes(self: &Self) -> &Archetypes
```



## bevy_ecs::world::World::as_unsafe_world_cell

*Function*

Creates a new [`UnsafeWorldCell`] view with complete read+write access.

```rust
fn as_unsafe_world_cell(self: & mut Self) -> UnsafeWorldCell
```



## bevy_ecs::world::World::as_unsafe_world_cell_readonly

*Function*

Creates a new [`UnsafeWorldCell`] view with only read access to everything.

```rust
fn as_unsafe_world_cell_readonly(self: &Self) -> UnsafeWorldCell
```



## bevy_ecs::world::World::change_tick

*Function*

Reads the current change tick of this world.

This does the same thing as [`read_change_tick()`](Self::read_change_tick), only this method
is more efficient since it does not require atomic synchronization.

```rust
fn change_tick(self: & mut Self) -> Tick
```



## bevy_ecs::world::World::check_change_ticks

*Function*

Iterates all component change ticks and clamps any older than [`MAX_CHANGE_AGE`](crate::change_detection::MAX_CHANGE_AGE).
This also triggers [`CheckChangeTicks`] observers and returns the same event here.

Calling this method prevents [`Tick`]s overflowing and thus prevents false positives when comparing them.

**Note:** Does nothing and returns `None` if the [`World`] counter has not been incremented at least [`CHECK_TICK_THRESHOLD`]
times since the previous pass.

```rust
fn check_change_ticks(self: & mut Self) -> Option<CheckChangeTicks>
```



## bevy_ecs::world::World::clear_all

*Function*

Clears all entities, resources, and non-send data.
This invalidates all [`Entity`] and resource fetches such as [`Res`](crate::system::Res),
[`ResMut`](crate::system::ResMut)

```rust
fn clear_all(self: & mut Self)
```



## bevy_ecs::world::World::clear_resources

*Function*

Clears all resources in this [`World`].

**Note:** Any resource fetch to this [`World`] will fail unless they are re-initialized,
including engine-internal resources that are only initialized on app/world construction.

This can easily cause systems expecting certain resources to immediately start panicking.
Use with caution.

```rust
fn clear_resources(self: & mut Self)
```



## bevy_ecs::world::World::clear_trackers

*Function*

Clears the internal component tracker state.

The world maintains some internal state about changed and removed components. This state
is used by [`RemovedComponents`] to provide access to the entities that had a specific type
of component removed since last tick.

The state is also used for change detection when accessing components and resources outside
of a system, for example via [`World::get_mut()`] or [`World::get_resource_mut()`].

By clearing this internal state, the world "forgets" about those changes, allowing a new round
of detection to be recorded.

When using `bevy_ecs` as part of the full Bevy engine, this method is called automatically
by `bevy_app::App::update` and `bevy_app::SubApp::update`, so you don't need to call it manually.
When using `bevy_ecs` as a separate standalone crate however, you do need to call this manually.

```
# use bevy_ecs::prelude::*;
# #[derive(Component, Default)]
# struct Transform;
// a whole new world
let mut world = World::new();

// you changed it
let entity = world.spawn(Transform::default()).id();

// change is detected
let transform = world.get_mut::<Transform>(entity).unwrap();
assert!(transform.is_changed());

// update the last change tick
world.clear_trackers();

// change is no longer detected
let transform = world.get_mut::<Transform>(entity).unwrap();
assert!(!transform.is_changed());
```

[`RemovedComponents`]: crate::lifecycle::RemovedComponents

```rust
fn clear_trackers(self: & mut Self)
```



## bevy_ecs::world::World::component_id

*Function*

Returns the [`ComponentId`] of the given [`Component`] type `T`.

The returned `ComponentId` is specific to the `World` instance
it was retrieved from and should not be used with another `World` instance.

Returns [`None`] if the `Component` type has not yet been initialized within
the `World` using [`World::register_component`].

```
use bevy_ecs::prelude::*;

let mut world = World::new();

#[derive(Component)]
struct ComponentA;

let component_a_id = world.register_component::<ComponentA>();

assert_eq!(component_a_id, world.component_id::<ComponentA>().unwrap())
```

# See also

* [`ComponentIdFor`](crate::component::ComponentIdFor)
* [`Components::component_id()`]
* [`Components::get_id()`]

```rust
fn component_id<T>(self: &Self) -> Option<ComponentId>
```



## bevy_ecs::world::World::components

*Function*

Retrieves this world's [`Components`] collection.

```rust
fn components(self: &Self) -> &Components
```



## bevy_ecs::world::World::despawn

*Function*

Despawns the given [`Entity`], if it exists.
This will also remove all of the entity's [`Components`](Component).

Returns `true` if the entity is successfully despawned and `false` if
the entity does not exist.
This counts despawning a not constructed entity as a success, and frees it to the allocator.
See [entity](crate::entity) module docs for more about construction.

# Note

This will also despawn the entities in any [`RelationshipTarget`](crate::relationship::RelationshipTarget) that is configured
to despawn descendants. For example, this will recursively despawn [`Children`](crate::hierarchy::Children).

```
use bevy_ecs::{component::Component, world::World};

#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let entity = world.spawn(Position { x: 0.0, y: 0.0 }).id();
assert!(world.despawn(entity));
assert!(world.get_entity(entity).is_err());
assert!(world.get::<Position>(entity).is_none());
```

```rust
fn despawn(self: & mut Self, entity: Entity) -> bool
```



## bevy_ecs::world::World::despawn_no_free

*Function*

Performs [`try_despawn_no_free`](Self::try_despawn_no_free), warning on errors.
See that method for more information.

```rust
fn despawn_no_free(self: & mut Self, entity: Entity) -> Option<Entity>
```



## bevy_ecs::world::World::entities_and_commands

*Function*

Simultaneously provides access to entity data and a command queue, which
will be applied when the world is next flushed.

This allows using borrowed entity data to construct commands where the
borrow checker would otherwise prevent it.

See [`DeferredWorld::entities_and_commands`] for the deferred version.

# Example

```rust
# use bevy_ecs::{prelude::*, world::DeferredWorld};
#[derive(Component)]
struct Targets(Vec<Entity>);
#[derive(Component)]
struct TargetedBy(Entity);

let mut world: World = // ...
#    World::new();
# let e1 = world.spawn_empty().id();
# let e2 = world.spawn_empty().id();
# let eid = world.spawn(Targets(vec![e1, e2])).id();
let (entities, mut commands) = world.entities_and_commands();

let entity = entities.get(eid).unwrap();
for &target in entity.get::<Targets>().unwrap().0.iter() {
    commands.entity(target).insert(TargetedBy(eid));
}
# world.flush();
# assert_eq!(world.get::<TargetedBy>(e1).unwrap().0, eid);
# assert_eq!(world.get::<TargetedBy>(e2).unwrap().0, eid);
```

```rust
fn entities_and_commands(self: & mut Self) -> (EntityFetcher, Commands)
```



## bevy_ecs::world::World::entity

*Function*

Returns [`EntityRef`]s that expose read-only operations for the given
`entities`. This will panic if any of the given entities do not exist. Use
[`World::get_entity`] if you want to check for entity existence instead
of implicitly panicking.

This function supports fetching a single entity or multiple entities:
- Pass an [`Entity`] to receive a single [`EntityRef`].
- Pass a slice of [`Entity`]s to receive a [`Vec<EntityRef>`].
- Pass an array of [`Entity`]s to receive an equally-sized array of [`EntityRef`]s.

# Panics

If any of the given `entities` do not exist in the world.

# Examples

## Single [`Entity`]

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let entity = world.spawn(Position { x: 0.0, y: 0.0 }).id();

let position = world.entity(entity).get::<Position>().unwrap();
assert_eq!(position.x, 0.0);
```

## Array of [`Entity`]s

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let e1 = world.spawn(Position { x: 0.0, y: 0.0 }).id();
let e2 = world.spawn(Position { x: 1.0, y: 1.0 }).id();

let [e1_ref, e2_ref] = world.entity([e1, e2]);
let e1_position = e1_ref.get::<Position>().unwrap();
assert_eq!(e1_position.x, 0.0);
let e2_position = e2_ref.get::<Position>().unwrap();
assert_eq!(e2_position.x, 1.0);
```

## Slice of [`Entity`]s

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let e1 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e2 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e3 = world.spawn(Position { x: 0.0, y: 1.0 }).id();

let ids = vec![e1, e2, e3];
for eref in world.entity(&ids[..]) {
    assert_eq!(eref.get::<Position>().unwrap().y, 1.0);
}
```

## [`EntityHashSet`](crate::entity::EntityHashSet)

```
# use bevy_ecs::{prelude::*, entity::EntityHashSet};
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let e1 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e2 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e3 = world.spawn(Position { x: 0.0, y: 1.0 }).id();

let ids = EntityHashSet::from_iter([e1, e2, e3]);
for (_id, eref) in world.entity(&ids) {
    assert_eq!(eref.get::<Position>().unwrap().y, 1.0);
}
```

[`EntityHashSet`]: crate::entity::EntityHashSet

```rust
fn entity<F>(self: &Self, entities: F) -> <F as >::Ref
```



## bevy_ecs::world::World::entity_mut

*Function*

Returns [`EntityMut`]s that expose read and write operations for the
given `entities`. This will panic if any of the given entities do not
exist. Use [`World::get_entity_mut`] if you want to check for entity
existence instead of implicitly panicking.

This function supports fetching a single entity or multiple entities:
- Pass an [`Entity`] to receive a single [`EntityWorldMut`].
   - This reference type allows for structural changes to the entity,
     such as adding or removing components, or despawning the entity.
- Pass a slice of [`Entity`]s to receive a [`Vec<EntityMut>`].
- Pass an array of [`Entity`]s to receive an equally-sized array of [`EntityMut`]s.
- Pass a reference to a [`EntityHashSet`](crate::entity::EntityHashMap) to receive an
  [`EntityHashMap<EntityMut>`](crate::entity::EntityHashMap).

In order to perform structural changes on the returned entity reference,
such as adding or removing components, or despawning the entity, only a
single [`Entity`] can be passed to this function. Allowing multiple
entities at the same time with structural access would lead to undefined
behavior, so [`EntityMut`] is returned when requesting multiple entities.

# Panics

If any of the given `entities` do not exist in the world.

# Examples

## Single [`Entity`]

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let entity = world.spawn(Position { x: 0.0, y: 0.0 }).id();

let mut entity_mut = world.entity_mut(entity);
let mut position = entity_mut.get_mut::<Position>().unwrap();
position.y = 1.0;
assert_eq!(position.x, 0.0);
entity_mut.despawn();
# assert!(world.get_entity_mut(entity).is_err());
```

## Array of [`Entity`]s

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let e1 = world.spawn(Position { x: 0.0, y: 0.0 }).id();
let e2 = world.spawn(Position { x: 1.0, y: 1.0 }).id();

let [mut e1_ref, mut e2_ref] = world.entity_mut([e1, e2]);
let mut e1_position = e1_ref.get_mut::<Position>().unwrap();
e1_position.x = 1.0;
assert_eq!(e1_position.x, 1.0);
let mut e2_position = e2_ref.get_mut::<Position>().unwrap();
e2_position.x = 2.0;
assert_eq!(e2_position.x, 2.0);
```

## Slice of [`Entity`]s

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let e1 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e2 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e3 = world.spawn(Position { x: 0.0, y: 1.0 }).id();

let ids = vec![e1, e2, e3];
for mut eref in world.entity_mut(&ids[..]) {
    let mut pos = eref.get_mut::<Position>().unwrap();
    pos.y = 2.0;
    assert_eq!(pos.y, 2.0);
}
```

## [`EntityHashSet`](crate::entity::EntityHashSet)

```
# use bevy_ecs::{prelude::*, entity::EntityHashSet};
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let e1 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e2 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let e3 = world.spawn(Position { x: 0.0, y: 1.0 }).id();

let ids = EntityHashSet::from_iter([e1, e2, e3]);
for (_id, mut eref) in world.entity_mut(&ids) {
    let mut pos = eref.get_mut::<Position>().unwrap();
    pos.y = 2.0;
    assert_eq!(pos.y, 2.0);
}
```

[`EntityHashSet`]: crate::entity::EntityHashSet

```rust
fn entity_mut<F>(self: & mut Self, entities: F) -> <F as >::Mut
```



## bevy_ecs::world::World::event_key

*Function*

Fetches the [`EventKey`] for this event type,
if it has already been generated.

This is used by various dynamically typed observer APIs,
such as [`DeferredWorld::trigger_raw`](crate::world::DeferredWorld::trigger_raw).

```rust
fn event_key<E>(self: &Self) -> Option<EventKey>
```



## bevy_ecs::world::World::flush

*Function*

Flushes queued entities and commands.

Queued entities will be spawned, and then commands will be applied.

```rust
fn flush(self: & mut Self)
```



## bevy_ecs::world::World::get_entity

*Function*

Returns [`EntityRef`]s that expose read-only operations for the given
`entities`, returning [`Err`] if any of the given entities do not exist.
Instead of immediately unwrapping the value returned from this function,
prefer [`World::entity`].

This function supports fetching a single entity or multiple entities:
- Pass an [`Entity`] to receive a single [`EntityRef`].
- Pass a slice of [`Entity`]s to receive a [`Vec<EntityRef>`].
- Pass an array of [`Entity`]s to receive an equally-sized array of [`EntityRef`]s.
- Pass a reference to a [`EntityHashSet`](crate::entity::EntityHashMap) to receive an
  [`EntityHashMap<EntityRef>`](crate::entity::EntityHashMap).

# Errors

If any of the given `entities` do not exist in the world, the first
[`Entity`] found to be missing will return an [`EntityNotSpawnedError`].

# Examples

For examples, see [`World::entity`].

[`EntityHashSet`]: crate::entity::EntityHashSet

```rust
fn get_entity<F>(self: &Self, entities: F) -> Result<<F as >::Ref, EntityNotSpawnedError>
```



## bevy_ecs::world::World::get_entity_mut

*Function*

Returns [`EntityMut`]s that expose read and write operations for the
given `entities`, returning [`Err`] if any of the given entities do not
exist. Instead of immediately unwrapping the value returned from this
function, prefer [`World::entity_mut`].

This function supports fetching a single entity or multiple entities:
- Pass an [`Entity`] to receive a single [`EntityWorldMut`].
   - This reference type allows for structural changes to the entity,
     such as adding or removing components, or despawning the entity.
- Pass a slice of [`Entity`]s to receive a [`Vec<EntityMut>`].
- Pass an array of [`Entity`]s to receive an equally-sized array of [`EntityMut`]s.
- Pass a reference to a [`EntityHashSet`](crate::entity::EntityHashMap) to receive an
  [`EntityHashMap<EntityMut>`](crate::entity::EntityHashMap).

In order to perform structural changes on the returned entity reference,
such as adding or removing components, or despawning the entity, only a
single [`Entity`] can be passed to this function. Allowing multiple
entities at the same time with structural access would lead to undefined
behavior, so [`EntityMut`] is returned when requesting multiple entities.

# Errors

- Returns [`EntityMutableFetchError::NotSpawned`] if any of the given `entities` do not exist in the world.
    - Only the first entity found to be missing will be returned.
- Returns [`EntityMutableFetchError::AliasedMutability`] if the same entity is requested multiple times.

# Examples

For examples, see [`World::entity_mut`].

[`EntityHashSet`]: crate::entity::EntityHashSet

```rust
fn get_entity_mut<F>(self: & mut Self, entities: F) -> Result<<F as >::Mut, EntityMutableFetchError>
```



## bevy_ecs::world::World::get_mut

*Function*

Retrieves a mutable reference to the given `entity`'s [`Component`] of the given type.
Returns `None` if the `entity` does not have a [`Component`] of the given type.
```
use bevy_ecs::{component::Component, world::World};

#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

let mut world = World::new();
let entity = world.spawn(Position { x: 0.0, y: 0.0 }).id();
let mut position = world.get_mut::<Position>(entity).unwrap();
position.x = 1.0;
```

```rust
fn get_mut<T>(self: & mut Self, entity: Entity) -> Option<Mut<T>>
```



## bevy_ecs::world::World::get_mut_by_id

*Function*

Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
Returns `None` if the `entity` does not have a [`Component`] of the given type.

**You should prefer to use the typed API [`World::get_mut`] where possible and only
use this in cases where the actual types are not known at compile time.**

```rust
fn get_mut_by_id(self: & mut Self, entity: Entity, component_id: ComponentId) -> Option<MutUntyped>
```



## bevy_ecs::world::World::get_non_send

*Function*

Gets a reference to the non-send data of the given type, if it exists.
Otherwise returns `None`.

# Panics
This function will panic if it isn't called from the same thread that the resource was inserted from.

```rust
fn get_non_send<R>(self: &Self) -> Option<&R>
```



## bevy_ecs::world::World::get_non_send_mut

*Function*

Gets a mutable reference to the non-send data of the given type, if it exists.
Otherwise returns `None`.

# Panics
This function will panic if it isn't called from the same thread that the resource was inserted from.

```rust
fn get_non_send_mut<R>(self: & mut Self) -> Option<Mut<R>>
```



## bevy_ecs::world::World::get_reflect

*Function*

Retrieves a reference to the given `entity`'s [`Component`] of the given `type_id` using
reflection.

Requires implementing [`Reflect`] for the [`Component`] (e.g., using [`#[derive(Reflect)`](derive@bevy_reflect::Reflect))
and `app.register_type::<TheComponent>()` to have been called[^note-reflect-impl].

If you want to call this with a [`ComponentId`], see [`World::components`] and [`Components::get_id`] to get
the corresponding [`TypeId`].

Also see the crate documentation for [`bevy_reflect`] for more information on
[`Reflect`] and bevy's reflection capabilities.

# Errors

See [`GetComponentReflectError`] for the possible errors and their descriptions.

# Example

```
use bevy_ecs::prelude::*;
use bevy_reflect::Reflect;
use std::any::TypeId;

// define a `Component` and derive `Reflect` for it
#[derive(Component, Reflect)]
struct MyComponent;

// create a `World` for this example
let mut world = World::new();

// Note: This is usually handled by `App::register_type()`, but this example cannot use `App`.
world.init_resource::<AppTypeRegistry>();
world.get_resource_mut::<AppTypeRegistry>().unwrap().write().register::<MyComponent>();

// spawn an entity with a `MyComponent`
let entity = world.spawn(MyComponent).id();

// retrieve a reflected reference to the entity's `MyComponent`
let comp_reflected: &dyn Reflect = world.get_reflect(entity, TypeId::of::<MyComponent>()).unwrap();

// make sure we got the expected type
assert!(comp_reflected.is::<MyComponent>());
```

# Note
Requires the `bevy_reflect` feature (included in the default features).

[`Components::get_id`]: crate::component::Components::get_id
[`ReflectFromPtr`]: bevy_reflect::ReflectFromPtr
[`TypeData`]: bevy_reflect::TypeData
[`Reflect`]: bevy_reflect::Reflect
[`App::register_type`]: ../../bevy_app/struct.App.html#method.register_type
[^note-reflect-impl]: More specifically: Requires [`TypeData`] for [`ReflectFromPtr`] to be registered for the given `type_id`,
    which is automatically handled when deriving [`Reflect`] and calling [`App::register_type`].

```rust
fn get_reflect(self: &Self, entity: Entity, type_id: TypeId) -> Result<&dyn Reflect, GetComponentReflectError>
```



## bevy_ecs::world::World::get_reflect_mut

*Function*

Retrieves a mutable reference to the given `entity`'s [`Component`] of the given `type_id` using
reflection.

Requires implementing [`Reflect`] for the [`Component`] (e.g., using [`#[derive(Reflect)`](derive@bevy_reflect::Reflect))
and `app.register_type::<TheComponent>()` to have been called.

This is the mutable version of [`World::get_reflect`], see its docs for more information
and an example.

Just calling this method does not trigger [change detection](crate::change_detection).

# Errors

See [`GetComponentReflectError`] for the possible errors and their descriptions.

# Example

See the documentation for [`World::get_reflect`].

# Note
Requires the feature `bevy_reflect` (included in the default features).

[`Reflect`]: bevy_reflect::Reflect

```rust
fn get_reflect_mut(self: & mut Self, entity: Entity, type_id: TypeId) -> Result<Mut<dyn Reflect>, GetComponentReflectError>
```



## bevy_ecs::world::World::get_resource

*Function*

Gets a reference to the resource of the given type if it exists

```rust
fn get_resource<R>(self: &Self) -> Option<&R>
```



## bevy_ecs::world::World::get_resource_change_ticks

*Function*

Retrieves the change ticks for the given resource.

```rust
fn get_resource_change_ticks<R>(self: &Self) -> Option<ComponentTicks>
```



## bevy_ecs::world::World::get_resource_mut

*Function*

Gets a mutable reference to the resource of the given type if it exists

```rust
fn get_resource_mut<R>(self: & mut Self) -> Option<Mut<R>>
```



## bevy_ecs::world::World::get_resource_mut_by_id

*Function*

Gets a pointer to the resource with the id [`ComponentId`] if it exists and is mutable.
The returned pointer may be used to modify the resource, as long as the mutable borrow
of the [`World`] is still valid.

**You should prefer to use the typed API [`World::get_resource_mut`] where possible and only
use this in cases where the actual types are not known at compile time.**

```rust
fn get_resource_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>
```



## bevy_ecs::world::World::get_resource_or_insert_with

*Function*

Gets a mutable reference to the resource of type `T` if it exists,
otherwise inserts the resource using the result of calling `func`.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Resource)]
struct MyResource(i32);

# let mut world = World::new();
let my_res = world.get_resource_or_insert_with(|| MyResource(10));
assert_eq!(my_res.0, 10);
```

```rust
fn get_resource_or_insert_with<R, impl FnOnce() -> R>(self: & mut Self, func: impl Trait) -> Mut<R>
```



## bevy_ecs::world::World::get_resource_ref

*Function*

Gets a reference including change detection to the resource of the given type if it exists.

```rust
fn get_resource_ref<R>(self: &Self) -> Option<Ref<R>>
```



## bevy_ecs::world::World::init_resource

*Function*

Initializes a new resource and returns the [`ComponentId`] created for it.

If the resource already exists, nothing happens.

The value given by the [`FromWorld::from_world`] method will be used.
Note that any resource with the [`Default`] trait automatically implements [`FromWorld`],
and those default values will be here instead.

```rust
fn init_resource<R>(self: & mut Self) -> ComponentId
```



## bevy_ecs::world::World::insert_batch

*Function*

For a given batch of ([`Entity`], [`Bundle`]) pairs,
adds the `Bundle` of components to each `Entity`.
This is faster than doing equivalent operations one-by-one.

A batch can be any type that implements [`IntoIterator`] containing `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`] or an array `[(Entity, Bundle); N]`.

This will overwrite any previous values of components shared by the `Bundle`.
See [`World::insert_batch_if_new`] to keep the old values instead.

# Panics

This function will panic if any of the associated entities do not exist.

For the fallible version, see [`World::try_insert_batch`].

```rust
fn insert_batch<I, B>(self: & mut Self, batch: I)
```



## bevy_ecs::world::World::insert_batch_if_new

*Function*

For a given batch of ([`Entity`], [`Bundle`]) pairs,
adds the `Bundle` of components to each `Entity` without overwriting.
This is faster than doing equivalent operations one-by-one.

A batch can be any type that implements [`IntoIterator`] containing `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`] or an array `[(Entity, Bundle); N]`.

This is the same as [`World::insert_batch`], but in case of duplicate
components it will leave the old values instead of replacing them with new ones.

# Panics

This function will panic if any of the associated entities do not exist.

For the fallible version, see [`World::try_insert_batch_if_new`].

```rust
fn insert_batch_if_new<I, B>(self: & mut Self, batch: I)
```



## bevy_ecs::world::World::insert_non_send

*Function*

Inserts new non-send data with the given `value`.

`NonSend` data cannot be sent across threads,
and do not need the `Send + Sync` bounds.
Systems with `NonSend` resources are always scheduled on the main thread.

# Panics
If a value is already present, this function will panic if called
from a different thread than where the original value was inserted from.

```rust
fn insert_non_send<R>(self: & mut Self, value: R)
```



## bevy_ecs::world::World::insert_non_send_by_id

*Function*

Inserts new `!Send` data with the given `value`. Will replace the value if it already
existed.

**You should prefer to use the typed API [`World::insert_non_send`] where possible and only
use this in cases where the actual types are not known at compile time.**

# Panics
If a value is already present, this function will panic if not called from the same
thread that the original value was inserted from.

# Safety
The value referenced by `value` must be valid for the given [`ComponentId`] of this world.

```rust
fn insert_non_send_by_id(self: & mut Self, component_id: ComponentId, value: OwningPtr, caller: MaybeLocation)
```



## bevy_ecs::world::World::insert_resource

*Function*

Inserts a new resource with the given `value`.

Resources are "unique" data of a given type.
If you insert a resource of a type that already exists,
you will overwrite any existing data.

```rust
fn insert_resource<R>(self: & mut Self, value: R)
```



## bevy_ecs::world::World::last_change_tick

*Function*

When called from within an exclusive system (a [`System`] that takes `&mut World` as its first
parameter), this method returns the [`Tick`] indicating the last time the exclusive system was run.

Otherwise, this returns the `Tick` indicating the last time that [`World::clear_trackers`] was called.

[`System`]: crate::system::System

```rust
fn last_change_tick(self: &Self) -> Tick
```



## bevy_ecs::world::World::modify_component

*Function*

Temporarily removes a [`Component`] `T` from the provided [`Entity`] and
runs the provided closure on it, returning the result if `T` was available.
This will trigger the `Remove` and `Discard` component hooks without
causing an archetype move.

This is most useful with immutable components, where removal and reinsertion
is the only way to modify a value.

If you do not need to ensure the above hooks are triggered, and your component
is mutable, prefer using [`get_mut`](World::get_mut).

# Examples

```rust
# use bevy_ecs::prelude::*;
#
#[derive(Component, PartialEq, Eq, Debug)]
#[component(immutable)]
struct Foo(bool);

# let mut world = World::default();
# world.register_component::<Foo>();
#
# let entity = world.spawn(Foo(false)).id();
#
world.modify_component(entity, |foo: &mut Foo| {
    foo.0 = true;
});
#
# assert_eq!(world.get::<Foo>(entity), Some(&Foo(true)));
```

```rust
fn modify_component<T, R, impl FnOnce(&mut T) -> R>(self: & mut Self, entity: Entity, f: impl Trait) -> Result<Option<R>, EntityMutableFetchError>
```



## bevy_ecs::world::World::modify_resource

*Function*

Temporarily removes a [`Resource`] `R` and
runs the provided closure on it, returning the result if `R` was available.
This will trigger the `Remove` and `Discard` component hooks without
causing an archetype move.

This is most useful with immutable resources, where removal and reinsertion
is the only way to modify a value.

If you do not need to ensure the above hooks are triggered, and your resource
is mutable, prefer using [`get_resource_mut`](World::get_resource_mut).

# Examples

```rust
# use bevy_ecs::prelude::*;
#
#[derive(Resource, PartialEq, Eq, Debug)]
#[component(immutable)]
struct Bar(bool);

# let mut world = World::default();
# world.insert_resource(Bar(false));
#
world.modify_resource(|bar: &mut Bar| {
    bar.0 = true;
});
#
# assert_eq!(world.get_resource::<Bar>(), Some(&Bar(true)));
```

```rust
fn modify_resource<R, S, impl FnOnce(&mut R) -> S>(self: & mut Self, f: impl Trait) -> Result<Option<S>, EntityMutableFetchError>
```



## bevy_ecs::world::World::observers

*Function*

Retrieves this world's [`Observers`] list

```rust
fn observers(self: &Self) -> &Observers
```



## bevy_ecs::world::World::query

*Function*

Returns [`QueryState`] for the given [`QueryData`], which is used to efficiently
run queries on the [`World`] by storing and reusing the [`QueryState`].
```
use bevy_ecs::{component::Component, entity::Entity, world::World};

#[derive(Component, Debug, PartialEq)]
struct Position {
  x: f32,
  y: f32,
}

#[derive(Component)]
struct Velocity {
  x: f32,
  y: f32,
}

let mut world = World::new();
let entities = world.spawn_batch(vec![
    (Position { x: 0.0, y: 0.0}, Velocity { x: 1.0, y: 0.0 }),
    (Position { x: 0.0, y: 0.0}, Velocity { x: 0.0, y: 1.0 }),
]).collect::<Vec<Entity>>();

let mut query = world.query::<(&mut Position, &Velocity)>();
for (mut position, velocity) in query.iter_mut(&mut world) {
   position.x += velocity.x;
   position.y += velocity.y;
}

assert_eq!(world.get::<Position>(entities[0]).unwrap(), &Position { x: 1.0, y: 0.0 });
assert_eq!(world.get::<Position>(entities[1]).unwrap(), &Position { x: 0.0, y: 1.0 });
```

To iterate over entities in a deterministic order,
sort the results of the query using the desired component as a key.
Note that this requires fetching the whole result set from the query
and allocation of a [`Vec`] to store it.

```
use bevy_ecs::{component::Component, entity::Entity, world::World};

#[derive(Component, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Order(i32);
#[derive(Component, PartialEq, Debug)]
struct Label(&'static str);

let mut world = World::new();
let a = world.spawn((Order(2), Label("second"))).id();
let b = world.spawn((Order(3), Label("third"))).id();
let c = world.spawn((Order(1), Label("first"))).id();
let mut entities = world.query::<(Entity, &Order, &Label)>()
    .iter(&world)
    .collect::<Vec<_>>();
// Sort the query results by their `Order` component before comparing
// to expected results. Query iteration order should not be relied on.
entities.sort_by_key(|e| e.1);
assert_eq!(entities, vec![
    (c, &Order(1), &Label("first")),
    (a, &Order(2), &Label("second")),
    (b, &Order(3), &Label("third")),
]);
```

```rust
fn query<D>(self: & mut Self) -> QueryState<D, ()>
```



## bevy_ecs::world::World::read_change_tick

*Function*

Reads the current change tick of this world.

If you have exclusive (`&mut`) access to the world, consider using [`change_tick()`](Self::change_tick),
which is more efficient since it does not require atomic synchronization.

```rust
fn read_change_tick(self: &Self) -> Tick
```



## bevy_ecs::world::World::register_bundle

*Function*

Registers all of the components in the given [`Bundle`] and returns both the component
ids and the bundle id.

This is largely equivalent to calling [`register_component`](Self::register_component) on each
component in the bundle.

```rust
fn register_bundle<B>(self: & mut Self) -> &BundleInfo
```



## bevy_ecs::world::World::register_component

*Function*

Registers a new [`Component`] type and returns the [`ComponentId`] created for it.

# Usage Notes
In most cases, you don't need to call this method directly since component registration
happens automatically during system initialization.

```rust
fn register_component<T>(self: & mut Self) -> ComponentId
```



## bevy_ecs::world::World::register_component_hooks

*Function*

Returns a mutable reference to the [`ComponentHooks`] for a [`Component`] type.

Will panic if `T` exists in any archetypes.

```rust
fn register_component_hooks<T>(self: & mut Self) -> & mut ComponentHooks
```



## bevy_ecs::world::World::register_component_with_descriptor

*Function*

Registers a new [`Component`] type and returns the [`ComponentId`] created for it.

This method differs from [`World::register_component`] in that it uses a [`ComponentDescriptor`]
to register the new component type instead of statically available type information. This
enables the dynamic registration of new component definitions at runtime for advanced use cases.

While the option to register a component from a descriptor is useful in type-erased
contexts, the standard [`World::register_component`] function should always be used instead
when type information is available at compile time.

```rust
fn register_component_with_descriptor(self: & mut Self, descriptor: ComponentDescriptor) -> ComponentId
```



## bevy_ecs::world::World::register_required_components

*Function*

Registers the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The [`Default`] `constructor` will be used for the creation of `R`.
If a custom constructor is desired, use [`World::register_required_components_with`] instead.

For the non-panicking version, see [`World::try_register_required_components`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. This limitation may be fixed in the future.

[required component]: Component#required-components

# Panics

Panics if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// Register B as required by A and C as required by B.
world.register_required_components::<A, B>();
world.register_required_components::<B, C>();

// This will implicitly also insert B and C with their Default constructors.
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(0), world.entity(id).get::<C>().unwrap());
```

```rust
fn register_required_components<T, R>(self: & mut Self)
```



## bevy_ecs::world::World::register_required_components_with

*Function*

Registers the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The given `constructor` will be used for the creation of `R`.
If a [`Default`] constructor is desired, use [`World::register_required_components`] instead.

For the non-panicking version, see [`World::try_register_required_components_with`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. This limitation may be fixed in the future.

[required component]: Component#required-components

# Panics

Panics if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// Register B and C as required by A and C as required by B.
// A requiring C directly will overwrite the indirect requirement through B.
world.register_required_components::<A, B>();
world.register_required_components_with::<B, C>(|| C(1));
world.register_required_components_with::<A, C>(|| C(2));

// This will implicitly also insert B with its Default constructor and C
// with the custom constructor defined by A.
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(2), world.entity(id).get::<C>().unwrap());
```

```rust
fn register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait)
```



## bevy_ecs::world::World::register_system

*Function*

Registers a system and returns a [`SystemId`] so it can later be called by [`World::run_system`].

It's possible to register multiple copies of the same system by calling this function
multiple times. If that's not what you want, consider using [`World::register_system_cached`]
instead.

This is different from adding systems to a [`Schedule`](crate::schedule::Schedule),
because the [`SystemId`] that is returned can be used anywhere in the [`World`] to run the associated system.
This allows for running systems in a pushed-based fashion.
Using a [`Schedule`](crate::schedule::Schedule) is still preferred for most cases
due to its better performance and ability to run non-conflicting systems simultaneously.

```rust
fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>
```



## bevy_ecs::world::World::register_system_cached

*Function*

Registers a system or returns its cached [`SystemId`].

If you want to run the system immediately and you don't need its `SystemId`, see
[`World::run_system_cached`].

The first time this function is called for a particular system, it will register it and
store its [`SystemId`] in a [`CachedSystemId`] resource for later. If you would rather
manage the `SystemId` yourself, or register multiple copies of the same system, use
[`World::register_system`] instead.

# Limitations

This function only accepts ZST (zero-sized) systems to guarantee that any two systems of
the same type must be equal. This means that closures that capture the environment, and
function pointers, are not accepted.

If you want to access values from the environment within a system, consider passing them in
as inputs via [`World::run_system_cached_with`]. If that's not an option, consider
[`World::register_system`] instead.

```rust
fn register_system_cached<I, O, M, S>(self: & mut Self, system: S) -> SystemId<I, O>
```



## bevy_ecs::world::World::register_tracked_boxed_system

*Function*

Similar to [`Self::register_tracked_system`], but allows passing in a
[`BoxedSystem`].

This is useful if the [`IntoSystem`] implementor has already been turned
into a [`System`](crate::system::System) trait object and put in a [`Box`].

```rust
fn register_tracked_boxed_system<I, O>(self: & mut Self, system: BoxedSystem<I, O>) -> SystemHandle<I, O>
```



## bevy_ecs::world::World::register_tracked_system

*Function*

Registers a system and returns a tracked [`SystemHandle`] so it can later
be called by [`World::run_system`]. The system entity will be automatically
queued for despawn when the last clone of the returned handle is dropped.

By default, unused tracked system entities are despawned by the
[`despawn_unused_registered_systems`] system in the `Last` schedule of
the default app. Otherwise, it needs to be run manually to ensure proper
cleanup of registered systems.

It's possible to register multiple copies of the same system by calling
this function multiple times. If that's not what you want, consider using
[`World::register_system_cached`] instead.

```rust
fn register_tracked_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemHandle<I, O>
```



## bevy_ecs::world::World::remove_non_send

*Function*

Removes `!Send` data from the world and returns it, if present.

`NonSend` resources cannot be sent across threads,
and do not need the `Send + Sync` bounds.
Systems with `NonSend` data are always scheduled on the main thread.

Returns `None` if a value was not previously present.

# Panics
If a value is present, this function will panic if called from a different
thread than where the value was inserted from.

```rust
fn remove_non_send<R>(self: & mut Self) -> Option<R>
```



## bevy_ecs::world::World::remove_resource

*Function*

Removes the resource of a given type and returns it, if it exists. Otherwise returns `None`.

```rust
fn remove_resource<R>(self: & mut Self) -> Option<R>
```



## bevy_ecs::world::World::resource

*Function*

Gets a reference to the resource of the given type

# Panics

Panics if the resource does not exist.
Use [`get_resource`](World::get_resource) instead if you want to handle this case.

If you want to instead insert a value if the resource does not exist,
use [`get_resource_or_insert_with`](World::get_resource_or_insert_with).

```rust
fn resource<R>(self: &Self) -> &R
```



## bevy_ecs::world::World::resource_mut

*Function*

Gets a mutable reference to the resource of the given type

# Panics

Panics if the resource does not exist.
Use [`get_resource_mut`](World::get_resource_mut) instead if you want to handle this case.

If you want to instead insert a value if the resource does not exist,
use [`get_resource_or_insert_with`](World::get_resource_or_insert_with).

```rust
fn resource_mut<R>(self: & mut Self) -> Mut<R>
```



## bevy_ecs::world::World::resource_scope

*Function*

Temporarily removes the requested resource from this [`World`], runs custom user code,
then re-adds the resource before returning.

This enables safe simultaneous mutable access to both a resource and the rest of the [`World`].
For more complex access patterns, consider using [`SystemState`](crate::system::SystemState).

# Panics

Panics if the resource does not exist.
Use [`try_resource_scope`](Self::try_resource_scope) instead if you want to handle this case.

# Example
```
use bevy_ecs::prelude::*;
#[derive(Resource)]
struct A(u32);
#[derive(Component)]
struct B(u32);
let mut world = World::new();
world.insert_resource(A(1));
let entity = world.spawn(B(1)).id();

world.resource_scope(|world, mut a: Mut<A>| {
    let b = world.get_mut::<B>(entity).unwrap();
    a.0 += b.0;
});
assert_eq!(world.get_resource::<A>().unwrap().0, 2);
```

# Note

If the world's resource metadata is cleared within the scope, such as by calling
[`World::clear_resources`] or [`World::clear_all`], the resource will *not* be re-inserted
at the end of the scope.

```rust
fn resource_scope<R, U, impl FnOnce(&mut World, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> U
```



## bevy_ecs::world::World::run_schedule

*Function*

Runs the [`Schedule`] associated with the `label` a single time.

The [`Schedule`] is fetched from the [`Schedules`] resource of the world by its label,
and system state is cached.

For simple testing use cases, call [`Schedule::run(&mut world)`](Schedule::run) instead.
This avoids the need to create a unique [`ScheduleLabel`].

# Panics

If the requested schedule does not exist.

```rust
fn run_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait)
```



## bevy_ecs::world::World::run_system

*Function*

Run stored systems by their [`SystemId`].
Before running a system, it must first be registered.
The method [`World::register_system`] stores a given system and returns a [`SystemId`].
This is different from [`RunSystemOnce::run_system_once`](crate::system::RunSystemOnce::run_system_once),
because it keeps local state between calls and change detection works correctly.

Also runs any queued-up commands.

In order to run a chained system with an input, use [`World::run_system_with`] instead.

# Examples

## Running a system

```
# use bevy_ecs::prelude::*;
fn increment(mut counter: Local<u8>) {
   *counter += 1;
   println!("{}", *counter);
}

let mut world = World::default();
let counter_one = world.register_system(increment);
let counter_two = world.register_system(increment);
world.run_system(counter_one); // -> 1
world.run_system(counter_one); // -> 2
world.run_system(counter_two); // -> 1
```

## Change detection

```
# use bevy_ecs::prelude::*;
#[derive(Resource, Default)]
struct ChangeDetector;

let mut world = World::default();
world.init_resource::<ChangeDetector>();
let detector = world.register_system(|change_detector: ResMut<ChangeDetector>| {
    if change_detector.is_changed() {
        println!("Something happened!");
    } else {
        println!("Nothing happened.");
    }
});

// Resources are changed when they are first added
let _ = world.run_system(detector); // -> Something happened!
let _ = world.run_system(detector); // -> Nothing happened.
world.resource_mut::<ChangeDetector>().set_changed();
let _ = world.run_system(detector); // -> Something happened!
```

## Getting system output

```
# use bevy_ecs::prelude::*;

#[derive(Resource)]
struct PlayerScore(i32);

#[derive(Resource)]
struct OpponentScore(i32);

fn get_player_score(player_score: Res<PlayerScore>) -> i32 {
  player_score.0
}

fn get_opponent_score(opponent_score: Res<OpponentScore>) -> i32 {
  opponent_score.0
}

let mut world = World::default();
world.insert_resource(PlayerScore(3));
world.insert_resource(OpponentScore(2));

let scoring_systems = [
  ("player", world.register_system(get_player_score)),
  ("opponent", world.register_system(get_opponent_score)),
];

for (label, scoring_system) in scoring_systems {
  println!("{label} has score {}", world.run_system(scoring_system).expect("system succeeded"));
}
```

```rust
fn run_system<O, impl Into<SystemId<(), O>>>(self: & mut Self, id: impl Trait) -> Result<O, RegisteredSystemError<(), O>>
```



## bevy_ecs::world::World::run_system_cached

*Function*

Runs a cached system, registering it if necessary.

See [`World::register_system_cached`] for more information.

```rust
fn run_system_cached<O, M, S>(self: & mut Self, system: S) -> Result<O, RegisteredSystemError<(), O>>
```



## bevy_ecs::world::World::run_system_cached_with

*Function*

Runs a cached system with an input, registering it if necessary.

To use the supplied input, the system should have a [`SystemInput`] as the first parameter.
See [`World::register_system_cached`] for more information.

```rust
fn run_system_cached_with<I, O, M, S>(self: & mut Self, system: S, input: <I as >::Inner) -> Result<O, RegisteredSystemError<I, O>>
```



## bevy_ecs::world::World::run_system_with

*Function*

Run a stored chained system by its [`SystemId`], providing an input value.
Before running a system, it must first be registered.
The method [`World::register_system`] stores a given system and returns a [`SystemId`].

To use the supplied input, the system should have a [`SystemInput`] as the first parameter.
Also runs any queued-up commands.

# Examples

```
# use bevy_ecs::prelude::*;
fn increment(In(increment_by): In<u8>, mut counter: Local<u8>) -> u8 {
  *counter += increment_by;
  *counter
}

let mut world = World::default();
let counter_one = world.register_system(increment);
let counter_two = world.register_system(increment);
assert_eq!(world.run_system_with(counter_one, 1).unwrap(), 1);
assert_eq!(world.run_system_with(counter_one, 20).unwrap(), 21);
assert_eq!(world.run_system_with(counter_two, 30).unwrap(), 30);
```

See [`World::run_system`] for more examples.

```rust
fn run_system_with<I, O, impl Into<SystemId<I, O>>>(self: & mut Self, id: impl Trait, input: <I as >::Inner) -> Result<O, RegisteredSystemError<I, O>>
```



## bevy_ecs::world::World::schedule_scope

*Function*

Temporarily removes the schedule associated with `label` from the world,
runs user code, and finally re-adds the schedule.

The [`Schedule`] is fetched from the [`Schedules`] resource of the world by its label,
and system state is cached.

# Examples

```
# use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
# #[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
# pub struct MySchedule;
# #[derive(Resource)]
# struct Counter(usize);
#
# let mut world = World::new();
# world.insert_resource(Counter(0));
# let mut schedule = Schedule::new(MySchedule);
# schedule.add_systems(tick_counter);
# world.init_resource::<Schedules>();
# world.add_schedule(schedule);
# fn tick_counter(mut counter: ResMut<Counter>) { counter.0 += 1; }
// Run the schedule five times.
world.schedule_scope(MySchedule, |world, schedule| {
    for _ in 0..5 {
        schedule.run(world);
    }
});
# assert_eq!(world.resource::<Counter>().0, 5);
```

For simple cases where you just need to call the schedule once,
consider using [`World::run_schedule`] instead.

# Panics

If the requested schedule does not exist.

```rust
fn schedule_scope<R, impl ScheduleLabel, impl FnOnce(&mut World, &mut Schedule) -> R>(self: & mut Self, label: impl Trait, f: impl Trait) -> R
```



## bevy_ecs::world::World::spawn

*Function*

Spawns a new [`Entity`] with a given [`Bundle`] of [components](`Component`) and returns
a corresponding [`EntityWorldMut`], which can be used to add components to the entity or
retrieve its id. In case large batches of entities need to be spawned, consider using
[`World::spawn_batch`] instead.

```
use bevy_ecs::{bundle::Bundle, component::Component, world::World};

#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
};

#[derive(Component)]
struct Name(&'static str);

#[derive(Bundle)]
struct PhysicsBundle {
    position: Position,
    velocity: Velocity,
}

let mut world = World::new();

// `spawn` can accept a single component:
world.spawn(Position { x: 0.0, y: 0.0 });

// It can also accept a tuple of components:
world.spawn((
    Position { x: 0.0, y: 0.0 },
    Velocity { x: 1.0, y: 1.0 },
));

// Or it can accept a pre-defined Bundle of components:
world.spawn(PhysicsBundle {
    position: Position { x: 2.0, y: 2.0 },
    velocity: Velocity { x: 0.0, y: 4.0 },
});

let entity = world
    // Tuples can also mix Bundles and Components
    .spawn((
        PhysicsBundle {
            position: Position { x: 2.0, y: 2.0 },
            velocity: Velocity { x: 0.0, y: 4.0 },
        },
        Name("Elaina Proctor"),
    ))
    // Calling id() will return the unique identifier for the spawned entity
    .id();
let position = world.entity(entity).get::<Position>().unwrap();
assert_eq!(position.x, 2.0);
```

```rust
fn spawn<B>(self: & mut Self, bundle: B) -> EntityWorldMut
```



## bevy_ecs::world::World::spawn_at

*Function*

Spawns the bundle on the valid but not spawned entity.
If the entity can not be spawned for any reason, returns an error.

If it succeeds, this declares the entity to have this bundle.

In general, you should prefer [`spawn`](Self::spawn).
Spawn internally calls this method, but it takes care of finding a suitable [`Entity`] for you.
This is made available for advanced use, which you can see at [`EntityAllocator::alloc`].

# Risk

It is possible to spawn an `entity` that has not been allocated yet;
however, doing so is currently a bad idea as the allocator may hand out this entity index in the future, assuming it to be not spawned.
This would cause a panic.

Manual spawning is a powerful tool, but must be used carefully.

# Example

Currently, this is primarily used to spawn entities that come from [`EntityAllocator::alloc`].
See that for an example.

```rust
fn spawn_at<B>(self: & mut Self, entity: Entity, bundle: B) -> Result<EntityWorldMut, SpawnError>
```



## bevy_ecs::world::World::spawn_batch

*Function*

Spawns a batch of entities with the same component [`Bundle`] type. Takes a given
[`Bundle`] iterator and returns a corresponding [`Entity`] iterator.
This is more efficient than spawning entities and adding components to them individually
using [`World::spawn`], but it is limited to spawning entities with the same [`Bundle`]
type, whereas spawning individually is more flexible.

```
use bevy_ecs::{component::Component, entity::Entity, world::World};

#[derive(Component)]
struct Str(&'static str);
#[derive(Component)]
struct Num(u32);

let mut world = World::new();
let entities = world.spawn_batch(vec![
  (Str("a"), Num(0)), // the first entity
  (Str("b"), Num(1)), // the second entity
]).collect::<Vec<Entity>>();

assert_eq!(entities.len(), 2);
```

```rust
fn spawn_batch<I>(self: & mut Self, iter: I) -> SpawnBatchIter<<I as >::IntoIter>
```



## bevy_ecs::world::World::spawn_empty

*Function*

Spawns a new [`Entity`] and returns a corresponding [`EntityWorldMut`], which can be used
to add components to the entity or retrieve its id.

```
use bevy_ecs::{component::Component, world::World};

#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}
#[derive(Component)]
struct Label(&'static str);
#[derive(Component)]
struct Num(u32);

let mut world = World::new();
let entity = world.spawn_empty()
    .insert(Position { x: 0.0, y: 0.0 }) // add a single component
    .insert((Num(1), Label("hello"))) // add a bundle of components
    .id();

let position = world.entity(entity).get::<Position>().unwrap();
assert_eq!(position.x, 0.0);
```

```rust
fn spawn_empty(self: & mut Self) -> EntityWorldMut
```



## bevy_ecs::world::World::storages

*Function*

Retrieves this world's [`Storages`] collection.

```rust
fn storages(self: &Self) -> &Storages
```



## bevy_ecs::world::World::trigger

*Function*

Triggers the given [`Event`], which will run any [`Observer`]s watching for it.

For a variant that borrows the `event` rather than consuming it, use [`World::trigger_ref`] instead.

```rust
fn trigger<'a, E>(self: & mut Self, event: E)
```



## bevy_ecs::world::World::trigger_dynamic_targets

*Function*

Triggers [`Observer`]s for `event_key` targeting `entity`, with untyped
event and trigger data.

Fires global and entity-scoped observers. Dynamic equivalent of
[`EntityWorldMut::trigger`].

# Safety

- `event_data` must point to a valid, aligned value whose layout matches
  what observers registered for this `event_key` expect.
- `trigger_data` must point to a valid, aligned value whose layout
  matches what observers registered for this `event_key` expect.

```rust
fn trigger_dynamic_targets(self: & mut Self, event_key: crate::event::EventKey, entity: Entity, event_data: bevy_ptr::PtrMut, trigger_data: bevy_ptr::PtrMut)
```



## bevy_ecs::world::World::trigger_ref

*Function*

Triggers the given mutable [`Event`] reference, which will run any [`Observer`]s watching for it.

Compared to [`World::trigger`], this method is most useful when it's necessary to check
or use the event after it has been modified by observers.

```rust
fn trigger_ref<'a, E>(self: & mut Self, event: & mut E)
```



## bevy_ecs::world::World::try_despawn_no_free

*Function*

Despawns the given `entity`, if it exists.
This will also remove all of the entity's [`Component`]s.

The *only* difference between this and [despawning](Self::despawn) an entity is that this does not release the `entity` to be reused.
It is up to the caller to either re-spawn or free the `entity`; otherwise, the [`EntityIndex`](crate::entity::EntityIndex) will not be able to be reused.
In general, [`despawn`](Self::despawn) should be used instead, which automatically allows the row to be reused.

Returns the new [`Entity`] if of the despawned [`EntityIndex`](crate::entity::EntityIndex), which should eventually either be re-spawned or freed to the allocator.
Returns an [`EntityDespawnError`] if the entity is not spawned.

# Note

This will also *despawn* the entities in any [`RelationshipTarget`](crate::relationship::RelationshipTarget) that is configured
to despawn descendants. For example, this will recursively despawn [`Children`](crate::hierarchy::Children).

# Example

There is no simple example in which this would be practical, but one use for this is a custom entity allocator.
Despawning internally calls this and frees the entity id to Bevy's default entity allocator.
The same principal can be used to create custom allocators with additional properties.
For example, this could be used to make an allocator that yields groups of consecutive [`EntityIndex`](crate::entity::EntityIndex)s, etc.
See [`EntityAllocator::alloc`] for more on this.

```rust
fn try_despawn_no_free(self: & mut Self, entity: Entity) -> Result<Entity, EntityDespawnError>
```



## bevy_ecs::world::World::try_insert_batch

*Function*

For a given batch of ([`Entity`], [`Bundle`]) pairs,
adds the `Bundle` of components to each `Entity`.
This is faster than doing equivalent operations one-by-one.

A batch can be any type that implements [`IntoIterator`] containing `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`] or an array `[(Entity, Bundle); N]`.

This will overwrite any previous values of components shared by the `Bundle`.
See [`World::try_insert_batch_if_new`] to keep the old values instead.

Returns a [`TryInsertBatchError`] if any of the provided entities do not exist.

For the panicking version, see [`World::insert_batch`].

```rust
fn try_insert_batch<I, B>(self: & mut Self, batch: I) -> Result<(), TryInsertBatchError>
```



## bevy_ecs::world::World::try_insert_batch_if_new

*Function*

For a given batch of ([`Entity`], [`Bundle`]) pairs,
adds the `Bundle` of components to each `Entity` without overwriting.
This is faster than doing equivalent operations one-by-one.

A batch can be any type that implements [`IntoIterator`] containing `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`] or an array `[(Entity, Bundle); N]`.

This is the same as [`World::try_insert_batch`], but in case of duplicate
components it will leave the old values instead of replacing them with new ones.

Returns a [`TryInsertBatchError`] if any of the provided entities do not exist.

For the panicking version, see [`World::insert_batch_if_new`].

```rust
fn try_insert_batch_if_new<I, B>(self: & mut Self, batch: I) -> Result<(), TryInsertBatchError>
```



## bevy_ecs::world::World::try_register_required_components

*Function*

Tries to register the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The [`Default`] `constructor` will be used for the creation of `R`.
If a custom constructor is desired, use [`World::register_required_components_with`] instead.

For the panicking version, see [`World::register_required_components`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. This limitation may be fixed in the future.

[required component]: Component#required-components

# Errors

Returns a [`RequiredComponentsError`] if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// Register B as required by A and C as required by B.
world.register_required_components::<A, B>();
world.register_required_components::<B, C>();

// Duplicate registration! This will fail.
assert!(world.try_register_required_components::<A, B>().is_err());

// This will implicitly also insert B and C with their Default constructors.
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(0), world.entity(id).get::<C>().unwrap());
```

```rust
fn try_register_required_components<T, R>(self: & mut Self) -> Result<(), RequiredComponentsError>
```



## bevy_ecs::world::World::try_register_required_components_with

*Function*

Tries to register the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The given `constructor` will be used for the creation of `R`.
If a [`Default`] constructor is desired, use [`World::register_required_components`] instead.

For the panicking version, see [`World::register_required_components_with`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. This limitation may be fixed in the future.

[required component]: Component#required-components

# Errors

Returns a [`RequiredComponentsError`] if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// Register B and C as required by A and C as required by B.
// A requiring C directly will overwrite the indirect requirement through B.
world.register_required_components::<A, B>();
world.register_required_components_with::<B, C>(|| C(1));
world.register_required_components_with::<A, C>(|| C(2));

// Duplicate registration! Even if the constructors were different, this would fail.
assert!(world.try_register_required_components_with::<B, C>(|| C(1)).is_err());

// This will implicitly also insert B with its Default constructor and C
// with the custom constructor defined by A.
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(2), world.entity(id).get::<C>().unwrap());
```

```rust
fn try_register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait) -> Result<(), RequiredComponentsError>
```



## bevy_ecs::world::World::try_resource_scope

*Function*

Temporarily removes the requested resource from this [`World`] if it exists, runs custom user code,
then re-adds the resource before returning. Returns `None` if the resource does not exist in this [`World`].

This enables safe simultaneous mutable access to both a resource and the rest of the [`World`].
For more complex access patterns, consider using [`SystemState`](crate::system::SystemState).

See also [`resource_scope`](Self::resource_scope).

# Note

If the world's resource metadata is cleared within the scope, such as by calling
[`World::clear_resources`] or [`World::clear_all`], the resource will *not* be re-inserted
at the end of the scope.

```rust
fn try_resource_scope<R, U, impl FnOnce(&mut World, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> Option<U>
```



## bevy_ecs::world::World::try_run_schedule

*Function*

Attempts to run the [`Schedule`] associated with the `label` a single time,
and returns a [`TryRunScheduleError`] if the schedule does not exist.

The [`Schedule`] is fetched from the [`Schedules`] resource of the world by its label,
and system state is cached.

For simple testing use cases, call [`Schedule::run(&mut world)`](Schedule::run) instead.

```rust
fn try_run_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Result<(), TryRunScheduleError>
```



## bevy_ecs::world::World::unregister_system

*Function*

Removes a registered system and returns the system, if it exists.
After removing a system, the [`SystemId`] becomes invalid and attempting to use it afterwards will result in errors.
Re-adding the removed system will register it on a new [`SystemId`].

If no system corresponds to the given [`SystemId`], this method returns an error.
Systems are also not allowed to remove themselves, this returns an error too.

```rust
fn unregister_system<I, O>(self: & mut Self, id: SystemId<I, O>) -> Result<RemovedSystem<I, O>, RegisteredSystemError<I, O>>
```



## bevy_ecs::world::World::unregister_system_cached

*Function*

Removes a cached system and its [`CachedSystemId`] resource.

See [`World::register_system_cached`] for more information.

```rust
fn unregister_system_cached<I, O, M, S>(self: & mut Self, _system: S) -> Result<RemovedSystem<I, O>, RegisteredSystemError<I, O>>
```



## bevy_ecs::world::World::write_message

*Function*

Writes a [`Message`].
This method returns the [`MessageId`] of the written `message`,
or [`None`] if the `message` could not be written.

```rust
fn write_message<M>(self: & mut Self, message: M) -> Option<MessageId<M>>
```



