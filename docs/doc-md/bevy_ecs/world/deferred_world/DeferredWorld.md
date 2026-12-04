**bevy_ecs > world > deferred_world > DeferredWorld**

# Module: world::deferred_world::DeferredWorld

## Contents

**Functions**

- [`commands`](#commands) - Creates a [`Commands`] instance that pushes to the world's command queue
- [`entities_and_commands`](#entities_and_commands) - Simultaneously provides access to entity data and a command queue, which
- [`entity_mut`](#entity_mut) - Returns [`EntityMut`]s that expose read and write operations for the
- [`get_entity_mut`](#get_entity_mut) - Returns [`EntityMut`]s that expose read and write operations for the
- [`get_non_send_mut`](#get_non_send_mut) - Gets a mutable reference to non-send data of the given type, if it exists.
- [`get_resource_mut`](#get_resource_mut) - Gets a mutable reference to the resource of the given type if it exists
- [`trigger_raw`](#trigger_raw) - Triggers all `event` observers for the given `targets`

---

## bevy_ecs::world::deferred_world::DeferredWorld::commands

*Function*

Creates a [`Commands`] instance that pushes to the world's command queue

```rust
fn commands(self: & mut Self) -> Commands
```



## bevy_ecs::world::deferred_world::DeferredWorld::entities_and_commands

*Function*

Simultaneously provides access to entity data and a command queue, which
will be applied when the [`World`] is next flushed.

This allows using borrowed entity data to construct commands where the
borrow checker would otherwise prevent it.

See [`World::entities_and_commands`] for the non-deferred version.

# Example

```rust
# use bevy_ecs::{prelude::*, world::DeferredWorld};
#[derive(Component)]
struct Targets(Vec<Entity>);
#[derive(Component)]
struct TargetedBy(Entity);

# let mut _world = World::new();
# let e1 = _world.spawn_empty().id();
# let e2 = _world.spawn_empty().id();
# let eid = _world.spawn(Targets(vec![e1, e2])).id();
let mut world: DeferredWorld = // ...
#   DeferredWorld::from(&mut _world);
let (entities, mut commands) = world.entities_and_commands();

let entity = entities.get(eid).unwrap();
for &target in entity.get::<Targets>().unwrap().0.iter() {
    commands.entity(target).insert(TargetedBy(eid));
}
# _world.flush();
# assert_eq!(_world.get::<TargetedBy>(e1).unwrap().0, eid);
# assert_eq!(_world.get::<TargetedBy>(e2).unwrap().0, eid);
```

```rust
fn entities_and_commands(self: & mut Self) -> (EntityFetcher, Commands)
```



## bevy_ecs::world::deferred_world::DeferredWorld::entity_mut

*Function*

Returns [`EntityMut`]s that expose read and write operations for the
given `entities`. This will panic if any of the given entities do not
exist. Use [`DeferredWorld::get_entity_mut`] if you want to check for
entity existence instead of implicitly panicking.

This function supports fetching a single entity or multiple entities:
- Pass an [`Entity`] to receive a single [`EntityMut`].
- Pass a slice of [`Entity`]s to receive a [`Vec<EntityMut>`].
- Pass an array of [`Entity`]s to receive an equally-sized array of [`EntityMut`]s.
- Pass an [`&EntityHashSet`] to receive an [`EntityHashMap<EntityMut>`].

**As [`DeferredWorld`] does not allow structural changes, all returned
references are [`EntityMut`]s, which do not allow structural changes
(i.e. adding/removing components or despawning the entity).**

# Panics

If any of the given `entities` do not exist in the world.

# Examples

## Single [`Entity`]

```
# use bevy_ecs::{prelude::*, world::DeferredWorld};
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

# let mut world = World::new();
# let entity = world.spawn(Position { x: 0.0, y: 0.0 }).id();
let mut world: DeferredWorld = // ...
#   DeferredWorld::from(&mut world);

let mut entity_mut = world.entity_mut(entity);
let mut position = entity_mut.get_mut::<Position>().unwrap();
position.y = 1.0;
assert_eq!(position.x, 0.0);
```

## Array of [`Entity`]s

```
# use bevy_ecs::{prelude::*, world::DeferredWorld};
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

# let mut world = World::new();
# let e1 = world.spawn(Position { x: 0.0, y: 0.0 }).id();
# let e2 = world.spawn(Position { x: 1.0, y: 1.0 }).id();
let mut world: DeferredWorld = // ...
#   DeferredWorld::from(&mut world);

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
# use bevy_ecs::{prelude::*, world::DeferredWorld};
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

# let mut world = World::new();
# let e1 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
# let e2 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
# let e3 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let mut world: DeferredWorld = // ...
#   DeferredWorld::from(&mut world);

let ids = vec![e1, e2, e3];
for mut eref in world.entity_mut(&ids[..]) {
    let mut pos = eref.get_mut::<Position>().unwrap();
    pos.y = 2.0;
    assert_eq!(pos.y, 2.0);
}
```

## [`&EntityHashSet`]

```
# use bevy_ecs::{prelude::*, entity::EntityHashSet, world::DeferredWorld};
#[derive(Component)]
struct Position {
  x: f32,
  y: f32,
}

# let mut world = World::new();
# let e1 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
# let e2 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
# let e3 = world.spawn(Position { x: 0.0, y: 1.0 }).id();
let mut world: DeferredWorld = // ...
#   DeferredWorld::from(&mut world);

let ids = EntityHashSet::from_iter([e1, e2, e3]);
for (_id, mut eref) in world.entity_mut(&ids) {
    let mut pos = eref.get_mut::<Position>().unwrap();
    pos.y = 2.0;
    assert_eq!(pos.y, 2.0);
}
```

[`EntityMut`]: crate::world::EntityMut
[`&EntityHashSet`]: crate::entity::EntityHashSet
[`EntityHashMap<EntityMut>`]: crate::entity::EntityHashMap
[`Vec<EntityMut>`]: alloc::vec::Vec

```rust
fn entity_mut<F>(self: & mut Self, entities: F) -> <F as >::DeferredMut
```



## bevy_ecs::world::deferred_world::DeferredWorld::get_entity_mut

*Function*

Returns [`EntityMut`]s that expose read and write operations for the
given `entities`, returning [`Err`] if any of the given entities do not
exist. Instead of immediately unwrapping the value returned from this
function, prefer [`World::entity_mut`].

This function supports fetching a single entity or multiple entities:
- Pass an [`Entity`] to receive a single [`EntityMut`].
- Pass a slice of [`Entity`]s to receive a [`Vec<EntityMut>`].
- Pass an array of [`Entity`]s to receive an equally-sized array of [`EntityMut`]s.
- Pass an [`&EntityHashSet`] to receive an [`EntityHashMap<EntityMut>`].

**As [`DeferredWorld`] does not allow structural changes, all returned
references are [`EntityMut`]s, which do not allow structural changes
(i.e. adding/removing components or despawning the entity).**

# Errors

- Returns [`EntityMutableFetchError::NotSpawned`] if any of the given `entities` do not exist in the world.
    - Only the first entity found to be missing will be returned.
- Returns [`EntityMutableFetchError::AliasedMutability`] if the same entity is requested multiple times.

# Examples

For examples, see [`DeferredWorld::entity_mut`].

[`EntityMut`]: crate::world::EntityMut
[`&EntityHashSet`]: crate::entity::EntityHashSet
[`EntityHashMap<EntityMut>`]: crate::entity::EntityHashMap
[`Vec<EntityMut>`]: alloc::vec::Vec

```rust
fn get_entity_mut<F>(self: & mut Self, entities: F) -> Result<<F as >::DeferredMut, EntityMutableFetchError>
```



## bevy_ecs::world::deferred_world::DeferredWorld::get_non_send_mut

*Function*

Gets a mutable reference to non-send data of the given type, if it exists.
Otherwise returns `None`.

# Panics
This function will panic if it isn't called from the same thread that the data was inserted from.

```rust
fn get_non_send_mut<R>(self: & mut Self) -> Option<Mut<R>>
```



## bevy_ecs::world::deferred_world::DeferredWorld::get_resource_mut

*Function*

Gets a mutable reference to the resource of the given type if it exists

```rust
fn get_resource_mut<R>(self: & mut Self) -> Option<Mut<R>>
```



## bevy_ecs::world::deferred_world::DeferredWorld::trigger_raw

*Function*

Triggers all `event` observers for the given `targets`

# Safety
- Caller must ensure `E` is accessible as the type represented by `event_key`

```rust
fn trigger_raw<'a, E>(self: & mut Self, event_key: EventKey, event: & mut E, trigger: & mut <E as >::Trigger, caller: MaybeLocation)
```



