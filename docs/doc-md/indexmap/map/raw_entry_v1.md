**indexmap > map > raw_entry_v1**

# Module: map::raw_entry_v1

## Contents

**Structs**

- [`RawEntryBuilder`](#rawentrybuilder) - A builder for computing where in an [`IndexMap`] a key-value pair would be stored.
- [`RawEntryBuilderMut`](#rawentrybuildermut) - A builder for computing where in an [`IndexMap`] a key-value pair would be stored.
- [`RawOccupiedEntryMut`](#rawoccupiedentrymut) - A raw view into an occupied entry in an [`IndexMap`].
- [`RawVacantEntryMut`](#rawvacantentrymut) - A view into a vacant raw entry in an [`IndexMap`].

**Enums**

- [`RawEntryMut`](#rawentrymut) - Raw entry for an existing key-value pair or a vacant location to

**Traits**

- [`RawEntryApiV1`](#rawentryapiv1) - Opt-in access to the experimental raw entry API.

---

## indexmap::map::raw_entry_v1::RawEntryApiV1

*Trait*

Opt-in access to the experimental raw entry API.

See the [`raw_entry_v1`][self] module documentation for more information.

**Methods:**

- `raw_entry_v1`: Creates a raw immutable entry builder for the [`IndexMap`].
- `raw_entry_mut_v1`: Creates a raw entry builder for the [`IndexMap`].



## indexmap::map::raw_entry_v1::RawEntryBuilder

*Struct*

A builder for computing where in an [`IndexMap`] a key-value pair would be stored.

This `struct` is created by the [`IndexMap::raw_entry_v1`] method, provided by the
[`RawEntryApiV1`] trait. See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- S

**Methods:**

- `fn from_key<Q>(self: Self, key: &Q) -> Option<(&'a K, &'a V)>` - Access an entry by key.
- `fn from_key_hashed_nocheck<Q>(self: Self, hash: u64, key: &Q) -> Option<(&'a K, &'a V)>` - Access an entry by a key and its hash.
- `fn from_hash<F>(self: Self, hash: u64, is_match: F) -> Option<(&'a K, &'a V)>` - Access an entry by hash.
- `fn from_hash_full<F>(self: Self, hash: u64, is_match: F) -> Option<(usize, &'a K, &'a V)>` - Access an entry by hash, including its index.
- `fn index_from_hash<F>(self: Self, hash: u64, is_match: F) -> Option<usize>` - Access the index of an entry by hash.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::map::raw_entry_v1::RawEntryBuilderMut

*Struct*

A builder for computing where in an [`IndexMap`] a key-value pair would be stored.

This `struct` is created by the [`IndexMap::raw_entry_mut_v1`] method, provided by the
[`RawEntryApiV1`] trait. See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- S

**Methods:**

- `fn from_key<Q>(self: Self, key: &Q) -> RawEntryMut<'a, K, V, S>` - Access an entry by key.
- `fn from_key_hashed_nocheck<Q>(self: Self, hash: u64, key: &Q) -> RawEntryMut<'a, K, V, S>` - Access an entry by a key and its hash.
- `fn from_hash<F>(self: Self, hash: u64, is_match: F) -> RawEntryMut<'a, K, V, S>` - Access an entry by hash.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::map::raw_entry_v1::RawEntryMut

*Enum*

Raw entry for an existing key-value pair or a vacant location to
insert one.

**Generic Parameters:**
- 'a
- K
- V
- S

**Variants:**
- `Occupied(RawOccupiedEntryMut<'a, K, V, S>)` - Existing slot with equivalent key.
- `Vacant(RawVacantEntryMut<'a, K, V, S>)` - Vacant slot (no equivalent key in the map).

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index where the key-value pair exists or may be inserted.
- `fn or_insert(self: Self, default_key: K, default_value: V) -> (&'a  mut K, &'a  mut V)` - Inserts the given default key and value in the entry if it is vacant and returns mutable
- `fn or_insert_with<F>(self: Self, call: F) -> (&'a  mut K, &'a  mut V)` - Inserts the result of the `call` function in the entry if it is vacant and returns mutable
- `fn and_modify<F>(self: Self, f: F) -> Self` - Modifies the entry if it is occupied.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::map::raw_entry_v1::RawOccupiedEntryMut

*Struct*

A raw view into an occupied entry in an [`IndexMap`].
It is part of the [`RawEntryMut`] enum.

**Generic Parameters:**
- 'a
- K
- V
- S

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index of the key-value pair
- `fn key(self: &Self) -> &K` - Gets a reference to the entry's key in the map.
- `fn key_mut(self: & mut Self) -> & mut K` - Gets a mutable reference to the entry's key in the map.
- `fn into_key(self: Self) -> &'a  mut K` - Converts into a mutable reference to the entry's key in the map,
- `fn get(self: &Self) -> &V` - Gets a reference to the entry's value in the map.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the entry's value in the map.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts into a mutable reference to the entry's value in the map,
- `fn get_key_value(self: &Self) -> (&K, &V)` - Gets a reference to the entry's key and value in the map.
- `fn get_key_value_mut(self: & mut Self) -> (& mut K, & mut V)` - Gets a reference to the entry's key and value in the map.
- `fn into_key_value_mut(self: Self) -> (&'a  mut K, &'a  mut V)` - Converts into a mutable reference to the entry's key and value in the map,
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry, and returns the entry's old value.
- `fn insert_key(self: & mut Self, key: K) -> K` - Sets the key of the entry, and returns the entry's old key.
- `fn remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn swap_remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn shift_remove(self: Self) -> V` - Remove the key, value pair stored in the map for this entry, and return the value.
- `fn remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn swap_remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn shift_remove_entry(self: Self) -> (K, V)` - Remove and return the key, value pair stored in the map for this entry
- `fn move_index(self: Self, to: usize)` - Moves the position of the entry to a new index
- `fn swap_indices(self: Self, other: usize)` - Swaps the position of entry with another.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::map::raw_entry_v1::RawVacantEntryMut

*Struct*

A view into a vacant raw entry in an [`IndexMap`].
It is part of the [`RawEntryMut`] enum.

**Generic Parameters:**
- 'a
- K
- V
- S

**Methods:**

- `fn index(self: &Self) -> usize` - Return the index where a key-value pair may be inserted.
- `fn insert(self: Self, key: K, value: V) -> (&'a  mut K, &'a  mut V)` - Inserts the given key and value into the map,
- `fn insert_hashed_nocheck(self: Self, hash: u64, key: K, value: V) -> (&'a  mut K, &'a  mut V)` - Inserts the given key and value into the map with the provided hash,
- `fn shift_insert(self: Self, index: usize, key: K, value: V) -> (&'a  mut K, &'a  mut V)` - Inserts the given key and value into the map at the given index,
- `fn shift_insert_hashed_nocheck(self: Self, index: usize, hash: u64, key: K, value: V) -> (&'a  mut K, &'a  mut V)` - Inserts the given key and value into the map with the provided hash

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



