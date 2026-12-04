**bevy_ecs > world > entity_access > component_fetch**

# Module: world::entity_access::component_fetch

## Contents

**Traits**

- [`DynamicComponentFetch`](#dynamiccomponentfetch) - Types that can be used to fetch components from an entity dynamically by

---

## bevy_ecs::world::entity_access::component_fetch::DynamicComponentFetch

*Trait*

Types that can be used to fetch components from an entity dynamically by
[`ComponentId`]s.

Provided implementations are:
- [`ComponentId`]: Returns a single untyped reference.
- `[ComponentId; N]` and `&[ComponentId; N]`: Returns a same-sized array of untyped references.
- `&[ComponentId]`: Returns a [`Vec`] of untyped references.
- [`&HashSet<ComponentId>`](HashSet): Returns a [`HashMap`] of IDs to untyped references.

# Performance

- The slice and array implementations perform an aliased mutability check in
  [`DynamicComponentFetch::fetch_mut`] that is `O(N^2)`.
- The [`HashSet`] implementation performs no such check as the type itself
  guarantees unique IDs.
- The single [`ComponentId`] implementation performs no such check as only
  one reference is returned.

# Safety

Implementor must ensure that:
- No aliased mutability is caused by the returned references.
- [`DynamicComponentFetch::fetch_ref`] returns only read-only references.

**Methods:**

- `Ref`: The read-only reference type returned by [`DynamicComponentFetch::fetch_ref`].
- `Mut`: The mutable reference type returned by [`DynamicComponentFetch::fetch_mut`].
- `fetch_ref`: Returns untyped read-only reference(s) to the component(s) with the
- `fetch_mut`: Returns untyped mutable reference(s) to the component(s) with the
- `fetch_mut_assume_mutable`: Returns untyped mutable reference(s) to the component(s) with the



