**bevy_ecs > observer > distributed_storage > Observer**

# Module: observer::distributed_storage::Observer

## Contents

**Functions**

- [`watch_entities`](#watch_entities) - Observes the given `entity` (in addition to any entity already being observed).
- [`watch_entity`](#watch_entity) - Observes the given `entity` (in addition to any entity already being observed).
- [`with_entity`](#with_entity) - Observes the given `entity` (in addition to any entity already being observed).
- [`with_event_key`](#with_event_key) - Observes the given `event_key`. This will cause the [`Observer`] to run whenever an event with the given [`EventKey`]

---

## bevy_ecs::observer::distributed_storage::Observer::watch_entities

*Function*

Observes the given `entity` (in addition to any entity already being observed).
This will cause the [`Observer`] to run whenever an [`EntityEvent::event_target`] is any of the `entities`.
Note that if this is called _after_ an [`Observer`] is spawned, it will produce no effects.

```rust
fn watch_entities<I>(self: & mut Self, entities: I)
```



## bevy_ecs::observer::distributed_storage::Observer::watch_entity

*Function*

Observes the given `entity` (in addition to any entity already being observed).
This will cause the [`Observer`] to run whenever an [`EntityEvent::event_target`] is the given `entity`.
Note that if this is called _after_ an [`Observer`] is spawned, it will produce no effects.

```rust
fn watch_entity(self: & mut Self, entity: Entity)
```



## bevy_ecs::observer::distributed_storage::Observer::with_entity

*Function*

Observes the given `entity` (in addition to any entity already being observed).
This will cause the [`Observer`] to run whenever an [`EntityEvent::event_target`] is the given `entity`.
Note that if this is called _after_ an [`Observer`] is spawned, it will produce no effects.

```rust
fn with_entity(self: Self, entity: Entity) -> Self
```



## bevy_ecs::observer::distributed_storage::Observer::with_event_key

*Function*

Observes the given `event_key`. This will cause the [`Observer`] to run whenever an event with the given [`EventKey`]
is triggered.
# Safety
The type of the `event_key` [`EventKey`] _must_ match the actual value
of the event passed into the observer system.

```rust
fn with_event_key(self: Self, event_key: EventKey) -> Self
```



