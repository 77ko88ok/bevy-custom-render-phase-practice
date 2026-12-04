**bevy_ecs > entity > EntityAllocator**

# Module: entity::EntityAllocator

## Contents

**Functions**

- [`alloc`](#alloc) - Allocates some [`Entity`].
- [`free`](#free) - This allows `freed` to be retrieved from [`alloc`](Self::alloc), etc.
- [`has_remote_allocator`](#has_remote_allocator) - Returns `true` when the `allocator` is connected to this [`EntityAllocator`]

---

## bevy_ecs::entity::EntityAllocator::alloc

*Function*

Allocates some [`Entity`].
The result could have come from a [`free`](Self::free) or be a brand new [`EntityIndex`].

The returned entity is valid and unique, but it is not yet spawned.
Using the id as if it were spawned may produce errors.
It can not be queried, and it has no [`EntityLocation`].
See module [docs](crate::entity) for more information about entity validity vs spawning.

This is different from empty entities, which are spawned and
just happen to have no components.

These ids must be used; otherwise, they will be forgotten.
For example, the result must be eventually used to either spawn an entity or be [`free`](Self::free)d.

# Panics

If there are no more entities available, this panics.


# Example

This is particularly useful when spawning entities in special ways.
For example, [`Commands`](crate::system::Commands) uses this to allocate an entity and [`spawn_at`](crate::world::World::spawn_at) it later.
But remember, since this entity is not queryable and is not discoverable, losing the returned [`Entity`] effectively leaks it, never to be used again!

```
# use bevy_ecs::{prelude::*};
let mut world = World::new();
let entity = world.entity_allocator().alloc();
// wait as long as you like
let entity_access = world.spawn_empty_at(entity).unwrap(); // or spawn_at(entity, my_bundle)
// treat it as a normal entity
entity_access.despawn();
```

More generally, manually spawning and [`despawn_no_free`](crate::world::World::despawn_no_free)ing entities allows you to skip Bevy's default entity allocator.
This is useful if you want to enforce properties about the [`EntityIndex`]s of a group of entities, make a custom allocator, etc.

```rust
fn alloc(self: &Self) -> Entity
```



## bevy_ecs::entity::EntityAllocator::free

*Function*

This allows `freed` to be retrieved from [`alloc`](Self::alloc), etc.
Freeing an [`Entity`] such that one [`EntityIndex`] is in the allocator in multiple places can cause panics when spawning the allocated entity.
Additionally, to differentiate versions of an [`Entity`], updating the [`EntityGeneration`] before freeing is a good idea
(but not strictly necessary if you don't mind [`Entity`] id aliasing.)

```rust
fn free(self: & mut Self, freed: Entity)
```



## bevy_ecs::entity::EntityAllocator::has_remote_allocator

*Function*

Returns `true` when the `allocator` is connected to this [`EntityAllocator`]
and its allocated [`Entity`] values can still be used in this world.

```rust
fn has_remote_allocator(self: &Self, allocator: &RemoteAllocator) -> bool
```



