**bevy_ecs > entity > Entities**

# Module: entity::Entities

## Contents

**Functions**

- [`any_spawned`](#any_spawned) - Returns true if there are any entity indices currently spawned.
- [`count_spawned`](#count_spawned) - Counts the number of entity indices currently spawned.
- [`get`](#get) - Returns the [`EntityLocation`] of an [`Entity`] if it is valid.
- [`get_spawned`](#get_spawned) - Returns the [`EntityLocation`] of an [`Entity`] if it is valid and spawned.

---

## bevy_ecs::entity::Entities::any_spawned

*Function*

Returns true if there are any entity indices currently spawned.
See the module docs for a more precise explanation of what spawning means.

```rust
fn any_spawned(self: &Self) -> bool
```



## bevy_ecs::entity::Entities::count_spawned

*Function*

Counts the number of entity indices currently spawned.
See the module docs for a more precise explanation of what spawning means.
Be aware that this is O(n) and is intended only to be used as a diagnostic for tests.

```rust
fn count_spawned(self: &Self) -> u32
```



## bevy_ecs::entity::Entities::get

*Function*

Returns the [`EntityLocation`] of an [`Entity`] if it is valid.
The location will be `None` if the entity is not spawned.
If you expect the entity to be spawned, use [`get_spawned`](Self::get_spawned).

This will fail if the [`Entity`] is not valid (ex: the generation is mismatched).

See the module [docs](crate::entity) for a full explanation of these ids, entity life cycles, and the meaning of this result.

```rust
fn get(self: &Self, entity: Entity) -> Result<Option<EntityLocation>, InvalidEntityError>
```



## bevy_ecs::entity::Entities::get_spawned

*Function*

Returns the [`EntityLocation`] of an [`Entity`] if it is valid and spawned.
This will return an error if the [`EntityGeneration`] of this entity has passed or if the [`EntityIndex`] is not spawned.

See the module [docs](crate::entity) for a full explanation of these ids, entity life cycles, and the meaning of this result.

```rust
fn get_spawned(self: &Self, entity: Entity) -> Result<EntityLocation, EntityNotSpawnedError>
```



