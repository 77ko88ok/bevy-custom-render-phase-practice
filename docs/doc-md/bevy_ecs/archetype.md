**bevy_ecs > archetype**

# Module: archetype

## Contents

**Structs**

- [`Archetype`](#archetype) - Metadata for a single archetype within a [`World`].
- [`ArchetypeEntity`](#archetypeentity) - Metadata about an [`Entity`] in a [`Archetype`].
- [`ArchetypeGeneration`](#archetypegeneration) - The next [`ArchetypeId`] in an [`Archetypes`] collection.
- [`ArchetypeId`](#archetypeid) - An opaque unique ID for a single [`Archetype`] within a [`World`].
- [`ArchetypeRecord`](#archetyperecord) - Metadata about how a component is stored in an [`Archetype`].
- [`ArchetypeRow`](#archetyperow) - An opaque location within a [`Archetype`].
- [`Archetypes`](#archetypes) - The backing store of all [`Archetype`]s within a [`World`].
- [`Edges`](#edges) - Archetypes and bundles form a graph. Adding or removing a bundle moves

**Type Aliases**

- [`ComponentIndex`](#componentindex) - Maps a [`ComponentId`] to the list of [`Archetypes`]([`Archetype`]) that contain the [`Component`](crate::component::Component),

---

## bevy_ecs::archetype::Archetype

*Struct*

Metadata for a single archetype within a [`World`].

For more information, see the *[module level documentation]*.

[`World`]: crate::world::World
[module level documentation]: crate::archetype

**Methods:**

- `fn id(self: &Self) -> ArchetypeId` - Fetches the ID for the archetype.
- `fn table_id(self: &Self) -> TableId` - Fetches the archetype's [`Table`] ID.
- `fn entities(self: &Self) -> &[ArchetypeEntity]` - Fetches the entities contained in this archetype.
- `fn entities_with_location(self: &Self) -> impl Trait` - Fetches the entities contained in this archetype.
- `fn table_components(self: &Self) -> impl Trait` - Gets an iterator of all of the components stored in [`Table`]s.
- `fn sparse_set_components(self: &Self) -> impl Trait` - Gets an iterator of all of the components stored in [`ComponentSparseSet`]s.
- `fn components(self: &Self) -> &[ComponentId]` - Returns a slice of all of the components in the archetype.
- `fn iter_components(self: &Self) -> impl Trait` - Gets an iterator of all of the components in the archetype.
- `fn component_count(self: &Self) -> usize` - Returns the total number of components in the archetype
- `fn edges(self: &Self) -> &Edges` - Fetches an immutable reference to the archetype's [`Edges`], a cache of
- `fn entity_table_row(self: &Self, row: ArchetypeRow) -> TableRow` - Fetches the row in the [`Table`] where the components for the entity at `index`
- `fn len(self: &Self) -> u32` - Gets the total number of entities that belong to the archetype.
- `fn is_empty(self: &Self) -> bool` - Checks if the archetype has any entities.
- `fn contains(self: &Self, component_id: ComponentId) -> bool` - Checks if the archetype contains a specific component. This runs in `O(1)` time.
- `fn get_storage_type(self: &Self, component_id: ComponentId) -> Option<StorageType>` - Gets the type of storage where a component in the archetype can be found.
- `fn has_add_hook(self: &Self) -> bool` - Returns true if any of the components in this archetype have `on_add` hooks
- `fn has_insert_hook(self: &Self) -> bool` - Returns true if any of the components in this archetype have `on_insert` hooks
- `fn has_discard_hook(self: &Self) -> bool` - Returns true if any of the components in this archetype have `on_discard` hooks
- `fn has_remove_hook(self: &Self) -> bool` - Returns true if any of the components in this archetype have `on_remove` hooks
- `fn has_despawn_hook(self: &Self) -> bool` - Returns true if any of the components in this archetype have `on_despawn` hooks
- `fn has_add_observer(self: &Self) -> bool` - Returns true if any of the components in this archetype have at least one [`Add`] observer
- `fn has_insert_observer(self: &Self) -> bool` - Returns true if any of the components in this archetype have at least one [`Insert`] observer
- `fn has_discard_observer(self: &Self) -> bool` - Returns true if any of the components in this archetype have at least one [`Discard`] observer
- `fn has_remove_observer(self: &Self) -> bool` - Returns true if any of the components in this archetype have at least one [`Remove`] observer
- `fn has_despawn_observer(self: &Self) -> bool` - Returns true if any of the components in this archetype have at least one [`Despawn`] observer



## bevy_ecs::archetype::ArchetypeEntity

*Struct*

Metadata about an [`Entity`] in a [`Archetype`].

**Methods:**

- `fn id(self: &Self) -> Entity` - The ID of the entity.
- `fn table_row(self: &Self) -> TableRow` - The row in the [`Table`] where the entity's components are stored.



## bevy_ecs::archetype::ArchetypeGeneration

*Struct*

The next [`ArchetypeId`] in an [`Archetypes`] collection.

This is used in archetype update methods to limit archetype updates to the
ones added since the last time the method ran.

**Tuple Struct**: `()`

**Methods:**

- `fn initial() -> Self` - The first archetype.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::archetype::ArchetypeId

*Struct*

An opaque unique ID for a single [`Archetype`] within a [`World`].

Archetype IDs are only valid for a given World, and are not globally unique.
Attempting to use an archetype ID on a world that it wasn't sourced from will
not return the archetype with the same components. The only exception to this is
[`EMPTY`] which is guaranteed to be identical for all Worlds.

[`World`]: crate::world::World
[`EMPTY`]: ArchetypeId::EMPTY

**Tuple Struct**: `()`

**Methods:**

- `fn new(index: usize) -> Self` - Create an `ArchetypeId` from a plain value.
- `fn index(self: Self) -> usize` - The plain value of this `ArchetypeId`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::archetype::ArchetypeRecord

*Struct*

Metadata about how a component is stored in an [`Archetype`].



## bevy_ecs::archetype::ArchetypeRow

*Struct*

An opaque location within a [`Archetype`].

This can be used in conjunction with [`ArchetypeId`] to find the exact location
of an [`Entity`] within a [`World`]. An entity's archetype and index can be
retrieved via [`Entities::get`].

[`World`]: crate::world::World
[`Entities::get`]: crate::entity::Entities

**Tuple Struct**: `()`

**Methods:**

- `fn new(index: NonMaxU32) -> Self` - Creates a `ArchetypeRow`.
- `fn index(self: Self) -> usize` - Gets the index of the row.
- `fn index_u32(self: Self) -> u32` - Gets the index of the row.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::archetype::Archetypes

*Struct*

The backing store of all [`Archetype`]s within a [`World`].

For more information, see the *[module level documentation]*.

[`World`]: crate::world::World
[module level documentation]: crate::archetype

**Methods:**

- `fn generation(self: &Self) -> ArchetypeGeneration` - Returns the "generation", a handle to the current highest archetype ID.
- `fn len(self: &Self) -> usize` - Fetches the total number of [`Archetype`]s within the world.
- `fn empty(self: &Self) -> &Archetype` - Fetches an immutable reference to the archetype without any components.
- `fn get(self: &Self, id: ArchetypeId) -> Option<&Archetype>` - Fetches an immutable reference to an [`Archetype`] using its
- `fn iter(self: &Self) -> impl Trait` - Returns a read-only iterator over all archetypes.
- `fn component_index(self: &Self) -> &ComponentIndex` - Get the component index

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, index: RangeFrom<ArchetypeGeneration>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: ArchetypeId) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: ArchetypeId) -> & mut <Self as >::Output`



## bevy_ecs::archetype::ComponentIndex

*Type Alias*: `bevy_platform::collections::HashMap<crate::ComponentId, bevy_platform::collections::HashMap<ArchetypeId, ArchetypeRecord>>`

Maps a [`ComponentId`] to the list of [`Archetypes`]([`Archetype`]) that contain the [`Component`](crate::component::Component),
along with an [`ArchetypeRecord`] which contains some metadata about how the component is stored in the archetype.



## bevy_ecs::archetype::Edges

*Struct*

Archetypes and bundles form a graph. Adding or removing a bundle moves
an [`Entity`] to a new [`Archetype`].

[`Edges`] caches the results of these moves. Each archetype caches
the result of a structural alteration. This can be used to monitor the
state of the archetype graph.

Note: This type only contains edges the [`World`] has already traversed.
If any of functions return `None`, it doesn't mean there is guaranteed
not to be a result of adding or removing that bundle, but rather that
operation that has moved an entity along that edge has not been performed
yet.

[`World`]: crate::world::World

**Methods:**

- `fn get_archetype_after_bundle_insert(self: &Self, bundle_id: BundleId) -> Option<ArchetypeId>` - Checks the cache for the target archetype when inserting a bundle into the
- `fn get_archetype_after_bundle_remove(self: &Self, bundle_id: BundleId) -> Option<Option<ArchetypeId>>` - Checks the cache for the target archetype when removing a bundle from the
- `fn get_archetype_after_bundle_take(self: &Self, bundle_id: BundleId) -> Option<Option<ArchetypeId>>` - Checks the cache for the target archetype when taking a bundle from the

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



