**bevy_ecs > storage > sparse_set**

# Module: storage::sparse_set

## Contents

**Structs**

- [`ComponentSparseSet`](#componentsparseset) - A sparse data structure of [`Component`](crate::component::Component)s.
- [`SparseSet`](#sparseset) - A map from `I` to `V` that combines dense and sparse storage.
- [`SparseSets`](#sparsesets) - A collection of [`ComponentSparseSet`] storages, indexed by [`ComponentId`]

**Traits**

- [`SparseSetIndex`](#sparsesetindex) - Represents something that can be stored in a [`SparseSet`] as an integer.

---

## bevy_ecs::storage::sparse_set::ComponentSparseSet

*Struct*

A sparse data structure of [`Component`](crate::component::Component)s.

Designed for relatively fast insertions and deletions.

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of component values in the sparse set.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the sparse set contains no component values.
- `fn contains(self: &Self, entity: Entity) -> bool` - Returns `true` if the sparse set has a component value for the provided `entity`.
- `fn get(self: &Self, entity: Entity) -> Option<Ptr>` - Returns a reference to the entity's component value.
- `fn get_with_ticks(self: &Self, entity: Entity) -> Option<(Ptr, ComponentTickCells)>` - Returns references to the entity's component value and its added and changed ticks.
- `fn get_added_tick(self: &Self, entity: Entity) -> Option<&UnsafeCell<Tick>>` - Returns a reference to the "added" tick of the entity's component value.
- `fn get_changed_tick(self: &Self, entity: Entity) -> Option<&UnsafeCell<Tick>>` - Returns a reference to the "changed" tick of the entity's component value.
- `fn get_ticks(self: &Self, entity: Entity) -> Option<ComponentTicks>` - Returns a reference to the "added" and "changed" ticks of the entity's component value.
- `fn get_changed_by(self: &Self, entity: Entity) -> MaybeLocation<Option<&UnsafeCell<&'static Location<'static>>>>` - Returns a reference to the calling location that last changed the entity's component value.
- `fn get_drop(self: &Self) -> Option<fn(...)>` - Returns the drop function for the component type stored in the sparse set,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_ecs::storage::sparse_set::SparseSet

*Struct*

A map from `I` to `V` that combines dense and sparse storage.

This is implemented as a sparse array mapping keys to dense indexes,
plus dense arrays of indexes and keys.

The key type, `I`, must implement [`SparseSetIndex`]
to allow conversion to and from array indexes.

This supports fast O(1) lookups, since they consist of one array index to map
the key to a dense index, followed by a second array index to find the value.

This may use a lot of excess memory if the set is sparsely populated,
since it stores an empty entry for each key.

Compared to a simple `Vec<Option<V>>`,
the dense storage of values takes less memory when `V` is large,
although the overhead of tracking which entries have values
may make it larger when `V` is small or the set is densely populated.

**Generic Parameters:**
- I
- V

**Methods:**

- `fn with_capacity(capacity: usize) -> Self` - Creates a new [`SparseSet`] with a specified initial capacity.
- `fn capacity(self: &Self) -> usize` - Returns the total number of elements the [`SparseSet`] can hold without needing to reallocate.
- `fn insert(self: & mut Self, index: I, value: V)` - Inserts `value` at `index`.
- `fn get_or_insert_with<impl FnOnce() -> V>(self: & mut Self, index: I, func: impl Trait) -> & mut V` - Returns a reference to the value for `index`, inserting one computed from `func`
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the sparse set contains no elements.
- `fn remove(self: & mut Self, index: I) -> Option<V>` - Removes and returns the value for `index`.
- `fn clear(self: & mut Self)` - Clears all of the elements from the sparse set.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the sparse set.
- `fn contains(self: &Self, index: I) -> bool` - Returns `true` if the sparse set contains a value for `index`.
- `fn get(self: &Self, index: I) -> Option<&V>` - Returns a reference to the value for `index`.
- `fn get_mut(self: & mut Self, index: I) -> Option<& mut V>` - Returns a mutable reference to the value for `index`.
- `fn indices(self: &Self) -> &[I]` - Returns an iterator visiting all keys (indices) in arbitrary order.
- `fn values(self: &Self) -> impl Trait` - Returns an iterator visiting all values in arbitrary order.
- `fn values_mut(self: & mut Self) -> impl Trait` - Returns an iterator visiting all values mutably in arbitrary order.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator visiting all key-value pairs in arbitrary order, with references to the values.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Returns an iterator visiting all key-value pairs in arbitrary order, with mutable references to the values.
- `fn new() -> Self` - Creates a new [`SparseSet`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::storage::sparse_set::SparseSetIndex

*Trait*

Represents something that can be stored in a [`SparseSet`] as an integer.

Ideally, the `usize` values should be very small (ie: incremented starting from
zero), as the number of bits needed to represent a `SparseSetIndex` in a `FixedBitSet`
is proportional to the **value** of those `usize`.

**Methods:**

- `sparse_set_index`: Gets the sparse set index corresponding to this instance.
- `get_sparse_set_index`: Creates a new instance of this type with the specified index.



## bevy_ecs::storage::sparse_set::SparseSets

*Struct*

A collection of [`ComponentSparseSet`] storages, indexed by [`ComponentId`]

Can be accessed via [`Storages`](crate::storage::Storages)

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of [`ComponentSparseSet`]s this collection contains.
- `fn is_empty(self: &Self) -> bool` - Returns true if this collection contains no [`ComponentSparseSet`]s.
- `fn iter(self: &Self) -> impl Trait` - An Iterator visiting all ([`ComponentId`], [`ComponentSparseSet`]) pairs.
- `fn get(self: &Self, component_id: ComponentId) -> Option<&ComponentSparseSet>` - Gets a reference to the [`ComponentSparseSet`] of a [`ComponentId`]. This may be `None` if the component has never been spawned.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



