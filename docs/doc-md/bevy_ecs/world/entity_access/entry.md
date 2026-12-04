**bevy_ecs > world > entity_access > entry**

# Module: world::entity_access::entry

## Contents

**Structs**

- [`OccupiedComponentEntry`](#occupiedcomponententry) - A view into an occupied entry in a [`EntityWorldMut`]. It is part of the [`OccupiedComponentEntry`] enum.
- [`VacantComponentEntry`](#vacantcomponententry) - A view into a vacant entry in a [`EntityWorldMut`]. It is part of the [`ComponentEntry`] enum.

**Enums**

- [`ComponentEntry`](#componententry) - A view into a single entity and component in a world, which may either be vacant or occupied.

---

## bevy_ecs::world::entity_access::entry::ComponentEntry

*Enum*

A view into a single entity and component in a world, which may either be vacant or occupied.

This `enum` can only be constructed from the [`entry`] method on [`EntityWorldMut`].

[`entry`]: EntityWorldMut::entry

**Generic Parameters:**
- 'w
- 'a
- T

**Variants:**
- `Occupied(OccupiedComponentEntry<'w, 'a, T>)` - An occupied entry.
- `Vacant(VacantComponentEntry<'w, 'a, T>)` - A vacant entry.

**Methods:**

- `fn and_modify<F>(self: Self, f: F) -> Self` - Provides in-place mutable access to an occupied entry.
- `fn or_default(self: Self) -> OccupiedComponentEntry<'w, 'a, T>` - Ensures the entry has this component by inserting the default value if empty, and
- `fn insert_entry(self: Self, component: T) -> OccupiedComponentEntry<'w, 'a, T>` - Replaces the component of the entry, and returns an [`OccupiedComponentEntry`].
- `fn or_insert(self: Self, default: T) -> OccupiedComponentEntry<'w, 'a, T>` - Ensures the entry has this component by inserting the given default if empty, and
- `fn or_insert_with<F>(self: Self, default: F) -> OccupiedComponentEntry<'w, 'a, T>` - Ensures the entry has this component by inserting the result of the default function if



## bevy_ecs::world::entity_access::entry::OccupiedComponentEntry

*Struct*

A view into an occupied entry in a [`EntityWorldMut`]. It is part of the [`OccupiedComponentEntry`] enum.

The contained entity must have the component type parameter if we have this struct.

**Generic Parameters:**
- 'w
- 'a
- T

**Methods:**

- `fn get(self: &Self) -> &T` - Gets a reference to the component in the entry.
- `fn insert(self: & mut Self, component: T)` - Replaces the component of the entry.
- `fn take(self: Self) -> T` - Removes the component from the entry and returns it.
- `fn get_mut(self: & mut Self) -> Mut<T>` - Gets a mutable reference to the component in the entry.
- `fn into_mut(self: Self) -> Mut<'a, T>` - Converts the [`OccupiedComponentEntry`] into a mutable reference to the value in the entry with



## bevy_ecs::world::entity_access::entry::VacantComponentEntry

*Struct*

A view into a vacant entry in a [`EntityWorldMut`]. It is part of the [`ComponentEntry`] enum.

**Generic Parameters:**
- 'w
- 'a
- T

**Methods:**

- `fn insert(self: Self, component: T) -> OccupiedComponentEntry<'w, 'a, T>` - Inserts the component into the [`VacantComponentEntry`] and returns an [`OccupiedComponentEntry`].



