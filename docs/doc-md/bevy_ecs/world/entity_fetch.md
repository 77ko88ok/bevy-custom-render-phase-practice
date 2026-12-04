**bevy_ecs > world > entity_fetch**

# Module: world::entity_fetch

## Contents

**Structs**

- [`EntityFetcher`](#entityfetcher) - Provides a safe interface for non-structural access to the entities in a [`World`].

**Traits**

- [`WorldEntityFetch`](#worldentityfetch) - Types that can be used to fetch [`Entity`] references from a [`World`].

---

## bevy_ecs::world::entity_fetch::EntityFetcher

*Struct*

Provides a safe interface for non-structural access to the entities in a [`World`].

This cannot add or remove components, or spawn or despawn entities,
making it relatively safe to access in concert with other ECS data.
This type can be constructed via [`World::entities_and_commands`],
or [`DeferredWorld::entities_and_commands`].

[`World`]: crate::world::World
[`World::entities_and_commands`]: crate::world::World::entities_and_commands
[`DeferredWorld::entities_and_commands`]: crate::world::DeferredWorld::entities_and_commands

**Generic Parameters:**
- 'w

**Methods:**

- `fn get<F>(self: &Self, entities: F) -> Result<<F as >::Ref, EntityNotSpawnedError>` - Returns [`EntityRef`]s that expose read-only operations for the given
- `fn get_mut<F>(self: & mut Self, entities: F) -> Result<<F as >::DeferredMut, EntityMutableFetchError>` - Returns [`EntityMut`]s that expose read and write operations for the



## bevy_ecs::world::entity_fetch::WorldEntityFetch

*Trait*

Types that can be used to fetch [`Entity`] references from a [`World`].

Provided implementations are:
- [`Entity`]: Fetch a single entity.
- `[Entity; N]`/`&[Entity; N]`: Fetch multiple entities, receiving a
  same-sized array of references.
- `&[Entity]`: Fetch multiple entities, receiving a vector of references.
- [`&EntityHashSet`](EntityHashSet): Fetch multiple entities, receiving a
  hash map of [`Entity`] IDs to references.

# Performance

- The slice and array implementations perform an aliased mutability check
  in [`WorldEntityFetch::fetch_mut`] that is `O(N^2)`.
- The single [`Entity`] implementation performs no such check as only one
  reference is returned.

# Safety

Implementor must ensure that:
- No aliased mutability is caused by the returned references.
- [`WorldEntityFetch::fetch_ref`] returns only read-only references.
- [`WorldEntityFetch::fetch_deferred_mut`] returns only non-structurally-mutable references.

[`World`]: crate::world::World

**Methods:**

- `Ref`: The read-only reference type returned by [`WorldEntityFetch::fetch_ref`].
- `Mut`: The mutable reference type returned by [`WorldEntityFetch::fetch_mut`].
- `DeferredMut`: The mutable reference type returned by [`WorldEntityFetch::fetch_deferred_mut`],
- `fetch_ref`: Returns read-only reference(s) to the entities with the given
- `fetch_mut`: Returns mutable reference(s) to the entities with the given [`Entity`]
- `fetch_deferred_mut`: Returns mutable reference(s) to the entities with the given [`Entity`]



