**litemap > map**

# Module: map

## Contents

**Structs**

- [`KeysIterWrap`](#keysiterwrap) - An [`Iterator`] adapter over the keys of a [`StoreIterable::KeyValueIter`].
- [`LiteMap`](#litemap) - A simple "flat" map based on a sorted vector
- [`OccupiedEntry`](#occupiedentry) - A view into an occupied entry in a `LiteMap`.
- [`VacantEntry`](#vacantentry) - A view into a vacant entry in a `LiteMap`.
- [`ValuesIterWrap`](#valuesiterwrap) - An [`Iterator`] adapter over the values of a [`StoreIterable::KeyValueIter`].

**Enums**

- [`Entry`](#entry) - An entry in a `LiteMap`, which may be either occupied or vacant.

---

## litemap::map::Entry

*Enum*

An entry in a `LiteMap`, which may be either occupied or vacant.

**Generic Parameters:**
- 'a
- K
- V
- S

**Variants:**
- `Occupied(OccupiedEntry<'a, K, V, S>)`
- `Vacant(VacantEntry<'a, K, V, S>)`

**Methods:**

- `fn or_insert(self: Self, default: V) -> &'a  mut V` - Ensures a value is in the entry by inserting the default value if empty,
- `fn or_default(self: Self) -> &'a  mut V` - Ensures a value is in the entry by inserting the result of the default function if empty,
- `fn or_insert_with<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting the result of the default function if empty,
- `fn and_modify<F>(self: Self, f: F) -> Self` - Provides in-place mutable access to an occupied entry before any

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## litemap::map::KeysIterWrap

*Struct*

An [`Iterator`] adapter over the keys of a [`StoreIterable::KeyValueIter`].

This `struct` is created by the [`LiteMap::keys`] method See its documentation for more.

**Generic Parameters:**
- I



## litemap::map::LiteMap

*Struct*

A simple "flat" map based on a sorted vector

See the [module level documentation][super] for why one should use this.

The API is roughly similar to that of [`std::collections::BTreeMap`].

**Generic Parameters:**
- K
- V
- S

**Methods:**

- `fn const_get_with_index(self: &Self, key: u32) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn get_indexed_range(self: &Self, range: Range<usize>) -> Option<LiteMap<K, V, &<S as >::Slice>>` - Creates a new [`LiteMap`] from a range of the current [`LiteMap`].
- `fn as_sliced(self: &Self) -> LiteMap<K, V, &<S as >::Slice>` - Borrows this [`LiteMap`] as one of its slice type.
- `fn as_slice(self: &Self) -> &<S as >::Slice` - Borrows the backing buffer of this [`LiteMap`] as its slice type.
- `fn const_get_with_index(self: &Self, key: u16) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn const_get_with_index(self: &Self, key: u8) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn entry(self: & mut Self, key: K) -> Entry<K, V, S>` - Gets the entry for the given key in the map for in-place manipulation.
- `fn const_get_with_index(self: &Self, key: &[u8]) -> Option<(usize, &'a V)>` - Const function to get the value associated with a `&[u8]` key, if it exists.
- `fn extend_from_litemap(self: & mut Self, other: Self) -> Option<Self>` - Insert all elements from `other` into this `LiteMap`.
- `fn const_get_with_index(self: &Self, key: isize) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn get<Q>(self: &Self, key: &Q) -> Option<&V>` - Get the value associated with `key`, if it exists.
- `fn get_by<impl FnMut(&K) -> Ordering>(self: &Self, predicate: impl Trait) -> Option<&V>` - Binary search the map with `predicate` to find a key, returning the value.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Returns whether `key` is contained in this map
- `fn find_index<Q>(self: &Self, key: &Q) -> Result<usize, usize>` - Obtain the index for a given key, or if the key is not found, the index
- `fn const_get_with_index(self: &Self, key: &str) -> Option<(usize, &'a V)>` - Const function to get the value associated with a `&str` key, if it exists.
- `fn get_mut<Q>(self: & mut Self, key: &Q) -> Option<& mut V>` - Get the value associated with `key`, if it exists, as a mutable reference.
- `fn try_append(self: & mut Self, key: K, value: V) -> Option<(K, V)>` - Appends `value` with `key` to the end of the underlying vector, returning
- `fn insert(self: & mut Self, key: K, value: V) -> Option<V>` - Insert `value` with `key`, returning the existing value if it exists.
- `fn try_insert(self: & mut Self, key: K, value: V) -> Option<(K, V)>` - Attempts to insert a unique entry into the map.
- `fn try_get_or_insert<E, impl FnOnce(&K) -> Result<V, E>>(self: & mut Self, key: K, value: impl Trait) -> Result<(usize, &V), E>` - Attempts to insert a unique entry into the map.
- `fn remove<Q>(self: & mut Self, key: &Q) -> Option<V>` - Remove the value at `key`, returning it if it exists.
- `fn const_get_with_index(self: &Self, key: i128) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn new() -> Self` - Create a new empty [`LiteMap`]
- `fn const_len(self: &Self) -> usize` - Const version of [`LiteMap::len()`] for a slice store.
- `fn const_is_empty(self: &Self) -> bool` - Const version of [`LiteMap::is_empty()`] for a slice store.
- `fn const_get_indexed_or_panic(self: &Self, index: usize) -> &'a (K, V)` - Const version of [`LiteMap::get_indexed()`] for a slice store.
- `fn const_get_with_index(self: &Self, key: i64) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn into_tuple_vec(self: Self) -> Vec<(K, V)>` - Convert a [`LiteMap`] into a sorted `Vec<(K, V)>`.
- `fn const_get_with_index(self: &Self, key: i32) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn from_sorted_store_unchecked(values: S) -> Self` - Construct a new [`LiteMap`] using the given values
- `fn retain<F>(self: & mut Self, predicate: F)` - Retains only the elements specified by the predicate.
- `fn const_get_with_index(self: &Self, key: i16) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn new_vec() -> Self` - Construct a new [`LiteMap`] backed by Vec
- `fn iter_mut(self: &'a  mut Self) -> <S as >::KeyValueIterMut` - Produce an ordered mutable iterator over key-value pairs
- `fn const_get_with_index(self: &Self, key: i8) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn len(self: &Self) -> usize` - The number of elements in the [`LiteMap`]
- `fn is_empty(self: &Self) -> bool` - Whether the [`LiteMap`] is empty
- `fn get_indexed(self: &Self, index: usize) -> Option<(&K, &V)>` - Get the key-value pair residing at a particular index
- `fn first(self: &Self) -> Option<(&K, &V)>` - Get the lowest-rank key/value pair from the `LiteMap`, if it exists.
- `fn last(self: &Self) -> Option<(&K, &V)>` - Get the highest-rank key/value pair from the `LiteMap`, if it exists.
- `fn to_boxed_keys_values<KB, VB, SB>(self: &Self) -> LiteMap<Box<KB>, Box<VB>, SB>` - Returns a new [`LiteMap`] with owned keys and values.
- `fn to_boxed_keys<KB, SB>(self: &Self) -> LiteMap<Box<KB>, V, SB>` - Returns a new [`LiteMap`] with owned keys and cloned values.
- `fn to_boxed_values<VB, SB>(self: &Self) -> LiteMap<K, Box<VB>, SB>` - Returns a new [`LiteMap`] with cloned keys and owned values.
- `fn with_capacity(capacity: usize) -> Self` - Construct a new [`LiteMap`] with a given capacity
- `fn clear(self: & mut Self)` - Remove all elements from the [`LiteMap`]
- `fn reserve(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more elements to be inserted into
- `fn const_get_with_index(self: &Self, key: usize) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn iter(self: &'a Self) -> <S as >::KeyValueIter` - Produce an ordered iterator over key-value pairs
- `fn iter_keys(self: &'a Self) -> impl Trait` - Produce an ordered iterator over keys
- `fn iter_values(self: &'a Self) -> impl Trait` - Produce an iterator over values, ordered by their keys
- `fn keys(self: &'a Self) -> KeysIterWrap<<S as >::KeyValueIter>` - Produce an ordered iterator over keys
- `fn values(self: &'a Self) -> ValuesIterWrap<<S as >::KeyValueIter>` - Produce an iterator over values, ordered by their keys
- `fn const_get_with_index(self: &Self, key: u128) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.
- `fn to_borrowed_keys_values<KB, VB, SB>(self: &'a Self) -> LiteMap<&'a KB, &'a VB, SB>` - Returns a new [`LiteMap`] with keys and values borrowed from this one.
- `fn to_borrowed_keys<KB, SB>(self: &'a Self) -> LiteMap<&'a KB, V, SB>` - Returns a new [`LiteMap`] with keys borrowed from this one and cloned values.
- `fn to_borrowed_values<VB, SB>(self: &'a Self) -> LiteMap<K, &'a VB, SB>` - Returns a new [`LiteMap`] with values borrowed from this one and cloned keys.
- `fn const_get_with_index(self: &Self, key: u64) -> Option<(usize, &'a V)>` - Const function to get the value associated with an integer key, if it exists.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Index**
  - `fn index(self: &Self, key: &K) -> &V`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: &K) -> & mut V`



## litemap::map::OccupiedEntry

*Struct*

A view into an occupied entry in a `LiteMap`.

**Generic Parameters:**
- 'a
- K
- V
- S

**Methods:**

- `fn key(self: &Self) -> &K` - Gets a reference to the key in the entry.
- `fn get(self: &Self) -> &V` - Gets a reference to the value in the entry.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the value in the entry.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts the entry into a mutable reference to the value in the entry with a lifetime bound to the map.
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry, and returns the entry's old value.
- `fn remove(self: Self) -> V` - Takes the value out of the entry, and returns it.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## litemap::map::VacantEntry

*Struct*

A view into a vacant entry in a `LiteMap`.

**Generic Parameters:**
- 'a
- K
- V
- S

**Methods:**

- `fn key(self: &Self) -> &K` - Gets a reference to the key that would be used when inserting a value through the `VacantEntry`.
- `fn insert(self: Self, value: V) -> &'a  mut V` - Sets the value of the entry with the `VacantEntry`'s key, and returns a mutable reference to it.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## litemap::map::ValuesIterWrap

*Struct*

An [`Iterator`] adapter over the values of a [`StoreIterable::KeyValueIter`].

This `struct` is created by the [`LiteMap::values`] method. See its documentation for more.

**Generic Parameters:**
- I



