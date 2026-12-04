**indexmap > inner > entry**

# Module: inner::entry

## Contents

**Structs**

- [`OccupiedEntry`](#occupiedentry) - A view into an occupied entry in an [`IndexMap`][crate::IndexMap].
- [`VacantEntry`](#vacantentry) - A view into a vacant entry in an [`IndexMap`][crate::IndexMap].

---

## indexmap::inner::entry::OccupiedEntry

*Struct*

A view into an occupied entry in an [`IndexMap`][crate::IndexMap].
It is part of the [`Entry`] enum.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index of the key-value pair
- `fn key(self: &Self) -> &K` - Gets a reference to the entry's key in the map.
- `fn get(self: &Self) -> &V` - Gets a reference to the entry's value in the map.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the entry's value in the map.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts into a mutable reference to the entry's value in the map,
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry to `value`, and returns the entry's old value.
- `fn remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn swap_remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn shift_remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn swap_remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn shift_remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn move_index(self: Self, to: usize)` - Moves the position of the entry to a new index
- `fn swap_indices(self: Self, other: usize)` - Swaps the position of entry with another.

**Trait Implementations:**

- **From**
  - `fn from(other: IndexedEntry<'a, K, V>) -> Self`
- **MutableEntryKey**
  - `fn key_mut(self: & mut Self) -> & mut <Self as >::Key`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::inner::entry::VacantEntry

*Struct*

A view into a vacant entry in an [`IndexMap`][crate::IndexMap].
It is part of the [`Entry`] enum.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index where a key-value pair may be inserted.
- `fn key(self: &Self) -> &K` - Gets a reference to the key that was used to find the entry.
- `fn into_key(self: Self) -> K` - Takes ownership of the key, leaving the entry vacant.
- `fn insert(self: Self, value: V) -> &'a  mut V` - Inserts the entry's key and the given value into the map, and returns a mutable reference
- `fn insert_entry(self: Self, value: V) -> OccupiedEntry<'a, K, V>` - Inserts the entry's key and the given value into the map, and returns an `OccupiedEntry`.
- `fn insert_sorted(self: Self, value: V) -> (usize, &'a  mut V)` - Inserts the entry's key and the given value into the map at its ordered
- `fn insert_sorted_by<F>(self: Self, value: V, cmp: F) -> (usize, &'a  mut V)` - Inserts the entry's key and the given value into the map at its ordered
- `fn insert_sorted_by_key<B, F>(self: Self, value: V, sort_key: F) -> (usize, &'a  mut V)` - Inserts the entry's key and the given value into the map at its ordered
- `fn shift_insert(self: Self, index: usize, value: V) -> &'a  mut V` - Inserts the entry's key and the given value into the map at the given index,
- `fn replace_index(self: Self, index: usize) -> (K, OccupiedEntry<'a, K, V>)` - Replaces the key at the given index with this entry's key, returning the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **MutableEntryKey**
  - `fn key_mut(self: & mut Self) -> & mut <Self as >::Key`



