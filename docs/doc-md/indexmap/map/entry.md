**indexmap > map > entry**

# Module: map::entry

## Contents

**Structs**

- [`IndexedEntry`](#indexedentry) - A view into an occupied entry in an [`IndexMap`][crate::IndexMap] obtained by index.

**Enums**

- [`Entry`](#entry) - Entry for an existing key-value pair in an [`IndexMap`][crate::IndexMap]

---

## indexmap::map::entry::Entry

*Enum*

Entry for an existing key-value pair in an [`IndexMap`][crate::IndexMap]
or a vacant location to insert one.

**Generic Parameters:**
- 'a
- K
- V

**Variants:**
- `Occupied(crate::inner::OccupiedEntry<'a, K, V>)` - Existing slot with equivalent key.
- `Vacant(crate::inner::VacantEntry<'a, K, V>)` - Vacant slot (no equivalent key in the map).

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index where the key-value pair exists or will be inserted.
- `fn insert_entry(self: Self, value: V) -> OccupiedEntry<'a, K, V>` - Sets the value of the entry (after inserting if vacant), and returns an `OccupiedEntry`.
- `fn or_insert(self: Self, default: V) -> &'a  mut V` - Inserts the given default value in the entry if it is vacant and returns a mutable
- `fn or_insert_with<F>(self: Self, call: F) -> &'a  mut V` - Inserts the result of the `call` function in the entry if it is vacant and returns a mutable
- `fn or_insert_with_key<F>(self: Self, call: F) -> &'a  mut V` - Inserts the result of the `call` function with a reference to the entry's key if it is
- `fn key(self: &Self) -> &K` - Gets a reference to the entry's key, either within the map if occupied,
- `fn and_modify<F>(self: Self, f: F) -> Self` - Modifies the entry if it is occupied.
- `fn or_default(self: Self) -> &'a  mut V` - Inserts a default-constructed value in the entry if it is vacant and returns a mutable

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **MutableEntryKey**
  - `fn key_mut(self: & mut Self) -> & mut <Self as >::Key`



## indexmap::map::entry::IndexedEntry

*Struct*

A view into an occupied entry in an [`IndexMap`][crate::IndexMap] obtained by index.

This `struct` is created from the [`get_index_entry`][crate::IndexMap::get_index_entry] method.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index of the key-value pair
- `fn key(self: &Self) -> &K` - Gets a reference to the entry's key in the map.
- `fn get(self: &Self) -> &V` - Gets a reference to the entry's value in the map.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the entry's value in the map.
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry to `value`, and returns the entry's old value.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts into a mutable reference to the entry's value in the map,
- `fn swap_remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn shift_remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn swap_remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn shift_remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn move_index(self: Self, to: usize)` - Moves the position of the entry to a new index
- `fn swap_indices(self: Self, other: usize)` - Swaps the position of entry with another.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **MutableEntryKey**
  - `fn key_mut(self: & mut Self) -> & mut <Self as >::Key`
- **From**
  - `fn from(other: OccupiedEntry<'a, K, V>) -> Self`



