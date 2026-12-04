**bevy_ecs > storage > table**

# Module: storage::table

## Contents

**Structs**

- [`Table`](#table) - A column-oriented [structure-of-arrays] based storage for [`Component`]s of entities
- [`TableId`](#tableid) - An opaque unique ID for a [`Table`] within a [`World`].
- [`TableRow`](#tablerow) - An opaque newtype for rows in [`Table`]s. Specifies a single row in a specific table.
- [`Tables`](#tables) - A collection of [`Table`] storages, indexed by [`TableId`]

---

## bevy_ecs::storage::table::Table

*Struct*

A column-oriented [structure-of-arrays] based storage for [`Component`]s of entities
in a [`World`].

Conceptually, a `Table` can be thought of as a `HashMap<ComponentId, Column>`, where
each [`Column`] is a type-erased `Vec<T: Component>`. Each row corresponds to a single entity
(i.e. index 3 in Column A and index 3 in Column B point to different components on the same
entity). Fetching components from a table involves fetching the associated column for a
component type (via its [`ComponentId`]), then fetching the entity's row within that column.

[structure-of-arrays]: https://en.wikipedia.org/wiki/AoS_and_SoA#Structure_of_arrays
[`Component`]: crate::component::Component
[`World`]: crate::world::World

**Methods:**

- `fn entities(self: &Self) -> &[Entity]` - Fetches a read-only slice of the entities stored within the [`Table`].
- `fn capacity(self: &Self) -> usize` - Get the capacity of this table, in entities.
- `fn get_data_slice_for<T>(self: &Self, component_id: ComponentId) -> Option<&[UnsafeCell<T>]>` - Get the data of the column matching `component_id` as a slice.
- `fn get_added_ticks_slice_for(self: &Self, component_id: ComponentId) -> Option<&[UnsafeCell<Tick>]>` - Get the added ticks of the column matching `component_id` as a slice.
- `fn get_changed_ticks_slice_for(self: &Self, component_id: ComponentId) -> Option<&[UnsafeCell<Tick>]>` - Get the changed ticks of the column matching `component_id` as a slice.
- `fn get_changed_by_slice_for(self: &Self, component_id: ComponentId) -> MaybeLocation<Option<&[UnsafeCell<&'static Location<'static>>]>>` - Fetches the calling locations that last changed the each component
- `fn get_changed_tick(self: &Self, component_id: ComponentId, row: TableRow) -> Option<&UnsafeCell<Tick>>` - Get the specific [`change tick`](Tick) of the component matching `component_id` in `row`.
- `fn get_added_tick(self: &Self, component_id: ComponentId, row: TableRow) -> Option<&UnsafeCell<Tick>>` - Get the specific [`added tick`](Tick) of the component matching `component_id` in `row`.
- `fn get_changed_by(self: &Self, component_id: ComponentId, row: TableRow) -> MaybeLocation<Option<&UnsafeCell<&'static Location<'static>>>>` - Get the specific calling location that changed the component matching `component_id` in `row`
- `fn get_ticks_unchecked(self: &Self, component_id: ComponentId, row: TableRow) -> Option<ComponentTicks>` - Get the [`ComponentTicks`] of the component matching `component_id` in `row`.
- `fn get_column(self: &Self, component_id: ComponentId) -> Option<&Column>` - Fetches a read-only reference to the [`Column`] for a given [`Component`] within the table.
- `fn has_column(self: &Self, component_id: ComponentId) -> bool` - Checks if the table contains a [`Column`] for a given [`Component`].
- `fn entity_count(self: &Self) -> u32` - Gets the number of entities currently being stored in the table.
- `fn get_drop_for(self: &Self, component_id: ComponentId) -> Option<fn(...)>` - Get the drop function for some component that is stored in this table.
- `fn component_count(self: &Self) -> usize` - Gets the number of components being stored in the table.
- `fn entity_capacity(self: &Self) -> usize` - Gets the maximum number of entities the table can currently store
- `fn is_empty(self: &Self) -> bool` - Checks if the [`Table`] is empty or not.
- `fn iter_columns(self: &Self) -> impl Trait` - Iterates over the [`Column`]s of the [`Table`].
- `fn get_component(self: &Self, component_id: ComponentId, row: TableRow) -> Option<Ptr>` - Get the component at a given `row`, if the [`Table`] stores components with the given `component_id`
- `fn get_summary_tick(self: &Self, component_id: ComponentId) -> Option<&AtomicTick>` - Returns a reference to this table's summary tick for the given

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_ecs::storage::table::TableId

*Struct*

An opaque unique ID for a [`Table`] within a [`World`].

Can be used with [`Tables::get`] to fetch the corresponding
table.

Each [`Archetype`] always points to a table via [`Archetype::table_id`].
Multiple archetypes can point to the same table so long as the components
stored in the table are identical, but do not share the same sparse set
components.

[`World`]: crate::world::World
[`Archetype`]: crate::archetype::Archetype
[`Archetype::table_id`]: crate::archetype::Archetype::table_id

**Tuple Struct**: `()`

**Methods:**

- `fn from_u32(index: u32) -> Self` - Creates a new [`TableId`].
- `fn from_usize(index: usize) -> Self` - Creates a new [`TableId`].
- `fn as_u32(self: Self) -> u32` - Gets the underlying table index from the ID.
- `fn as_usize(self: Self) -> usize` - Gets the underlying table index from the ID.
- `fn empty() -> Self` - The [`TableId`] of the [`Table`] without any components.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::storage::table::TableRow

*Struct*

An opaque newtype for rows in [`Table`]s. Specifies a single row in a specific table.

Values of this type are retrievable from [`Archetype::entity_table_row`] and can be
used alongside [`Archetype::table_id`] to fetch the exact table and row where an
[`Entity`]'s components are stored.

Values of this type are only valid so long as entities have not moved around.
Adding and removing components from an entity, or despawning it will invalidate
potentially any table row in the table the entity was previously stored in. Users
should *always* fetch the appropriate row from the entity's [`Archetype`] before
fetching the entity's components.

[`Archetype`]: crate::archetype::Archetype
[`Archetype::entity_table_row`]: crate::archetype::Archetype::entity_table_row
[`Archetype::table_id`]: crate::archetype::Archetype::table_id

**Tuple Struct**: `()`

**Methods:**

- `fn new(index: NonMaxU32) -> Self` - Creates a [`TableRow`].
- `fn index(self: Self) -> usize` - Gets the index of the row as a [`usize`].
- `fn index_u32(self: Self) -> u32` - Gets the index of the row as a [`usize`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::storage::table::Tables

*Struct*

A collection of [`Table`] storages, indexed by [`TableId`]

Can be accessed via [`Storages`](crate::storage::Storages)

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of [`Table`]s this collection contains
- `fn is_empty(self: &Self) -> bool` - Returns true if this collection contains no [`Table`]s
- `fn get(self: &Self, id: TableId) -> Option<&Table>` - Fetches a [`Table`] by its [`TableId`].
- `fn iter(self: &Self) -> core::slice::Iter<Table>` - Iterates through all of the tables stored within in [`TableId`] order.

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, index: TableId) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: TableId) -> & mut <Self as >::Output`
- **Default**
  - `fn default() -> Self`



