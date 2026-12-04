**bevy_ecs > world > spawn_batch**

# Module: world::spawn_batch

## Contents

**Structs**

- [`SpawnBatchIter`](#spawnbatchiter) - An iterator that spawns a series of entities and returns the [ID](Entity) of

---

## bevy_ecs::world::spawn_batch::SpawnBatchIter

*Struct*

An iterator that spawns a series of entities and returns the [ID](Entity) of
each spawned entity.

If this iterator is not fully exhausted, any remaining entities will be spawned when this type is dropped.

**Generic Parameters:**
- 'w
- I

**Traits:** FusedIterator, EntitySetIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<Entity>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Drop**
  - `fn drop(self: & mut Self)`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



