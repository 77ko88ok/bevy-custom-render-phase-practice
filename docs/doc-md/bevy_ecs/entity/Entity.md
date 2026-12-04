**bevy_ecs > entity > Entity**

# Module: entity::Entity

## Contents

**Functions**

- [`from_bits`](#from_bits) - Reconstruct an `Entity` previously destructured with [`Entity::to_bits`].
- [`from_index`](#from_index) - Creates a new entity ID with the specified `index` and an unspecified generation.
- [`generation`](#generation) - Returns the generation of this Entity's index. The generation is incremented each time an
- [`index`](#index) - Return a transiently unique identifier.
- [`to_bits`](#to_bits) - Convert to a form convenient for passing outside of rust.

---

## bevy_ecs::entity::Entity::from_bits

*Function*

Reconstruct an `Entity` previously destructured with [`Entity::to_bits`].

Only useful when applied to results from `to_bits` in the same instance of an application.

# Panics

This method will likely panic if given `u64` values that did not come from [`Entity::to_bits`].

```rust
fn from_bits(bits: u64) -> Self
```



## bevy_ecs::entity::Entity::from_index

*Function*

Creates a new entity ID with the specified `index` and an unspecified generation.

# Note

Spawning a specific `entity` value is __rarely the right choice__. Most apps should favor
[`Commands::spawn`](crate::system::Commands::spawn). This method should generally
only be used for sharing entities across apps, and only when they have a scheme
worked out to share an index space (which doesn't happen by default).

In general, one should not try to synchronize the ECS by attempting to ensure that
`Entity` lines up between instances, but instead insert a secondary identifier as
a component.

```rust
fn from_index(index: EntityIndex) -> Entity
```



## bevy_ecs::entity::Entity::generation

*Function*

Returns the generation of this Entity's index. The generation is incremented each time an
entity with a given index is despawned. This serves as a "count" of the number of times a
given index has been reused (index, generation) pairs uniquely identify a given Entity.

```rust
fn generation(self: Self) -> EntityGeneration
```



## bevy_ecs::entity::Entity::index

*Function*

Return a transiently unique identifier.
See also [`EntityIndex`].

No two simultaneously-live entities share the same index, but dead entities' indices may collide
with both live and dead entities. Useful for compactly representing entities within a
specific snapshot of the world, such as when serializing.

```rust
fn index(self: Self) -> EntityIndex
```



## bevy_ecs::entity::Entity::to_bits

*Function*

Convert to a form convenient for passing outside of rust.

Only useful for identifying entities within the same instance of an application. Do not use
for serialization between runs.

No particular structure is guaranteed for the returned bits.

```rust
fn to_bits(self: Self) -> u64
```



