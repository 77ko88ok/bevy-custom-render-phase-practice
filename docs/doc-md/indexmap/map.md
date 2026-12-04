**indexmap > map**

# Module: map

## Contents

**Modules**

- [`raw_entry_v1`](#raw_entry_v1) - Opt-in access to the experimental raw entry API.
- [`serde_seq`](#serde_seq) - Functions to serialize and deserialize an [`IndexMap`] as an ordered sequence.

**Structs**

- [`IndexMap`](#indexmap) - A hash table where the iteration order of the key-value pairs is independent

---

## indexmap::map::IndexMap

*Struct*

A hash table where the iteration order of the key-value pairs is independent
of the hash values of the keys.

The interface is closely compatible with the standard
[`HashMap`][std::collections::HashMap],
but also has additional features.

# Order

The key-value pairs have a consistent order that is determined by
the sequence of insertion and removal calls on the map. The order does
not depend on the keys or the hash function at all.

All iterators traverse the map in *the order*.

The insertion order is preserved, with **notable exceptions** like the
[`.remove()`][Self::remove] or [`.swap_remove()`][Self::swap_remove] methods.
Methods such as [`.sort_by()`][Self::sort_by] of
course result in a new order, depending on the sorting order.

# Indices

The key-value pairs are indexed in a compact range without holes in the
range `0..self.len()`. For example, the method `.get_full` looks up the
index for a key, and the method `.get_index` looks up the key-value pair by
index.

# Examples

```
use indexmap::IndexMap;

// count the frequency of each letter in a sentence.
let mut letters = IndexMap::new();
for ch in "a short treatise on fungi".chars() {
    *letters.entry(ch).or_insert(0) += 1;
}

assert_eq!(letters[&'s'], 2);
assert_eq!(letters[&'t'], 3);
assert_eq!(letters[&'u'], 1);
assert_eq!(letters.get(&'y'), None);
```

**Generic Parameters:**
- K
- V
- S

**Methods:**

- `fn new() -> Self` - Create a new map. (Does not allocate.)
- `fn with_capacity(n: usize) -> Self` - Create a new map with capacity for `n` key-value pairs. (Does not
- `fn pop(self: & mut Self) -> Option<(K, V)>` - Remove the last key-value pair
- `fn pop_if<impl FnOnce(&K, &mut V) -> bool>(self: & mut Self, predicate: impl Trait) -> Option<(K, V)>` - Removes and returns the last key-value pair from a map if the predicate
- `fn retain<F>(self: & mut Self, keep: F)` - Scan through each key-value pair in the map and keep those where the
- `fn sort_keys(self: & mut Self)` - Sort the map's key-value pairs by the default ordering of the keys.
- `fn sort_by<F>(self: & mut Self, cmp: F)` - Sort the map's key-value pairs in place using the comparison
- `fn sorted_by<F>(self: Self, cmp: F) -> IntoIter<K, V>` - Sort the key-value pairs of the map and return a by-value iterator of
- `fn sort_by_key<T, F>(self: & mut Self, sort_key: F)` - Sort the map's key-value pairs in place using a sort-key extraction function.
- `fn sort_unstable_keys(self: & mut Self)` - Sort the map's key-value pairs by the default ordering of the keys, but
- `fn sort_unstable_by<F>(self: & mut Self, cmp: F)` - Sort the map's key-value pairs in place using the comparison function `cmp`, but
- `fn sorted_unstable_by<F>(self: Self, cmp: F) -> IntoIter<K, V>` - Sort the key-value pairs of the map and return a by-value iterator of
- `fn sort_unstable_by_key<T, F>(self: & mut Self, sort_key: F)` - Sort the map's key-value pairs in place using a sort-key extraction function.
- `fn sort_by_cached_key<T, F>(self: & mut Self, sort_key: F)` - Sort the map's key-value pairs in place using a sort-key extraction function.
- `fn binary_search_keys(self: &Self, x: &K) -> Result<usize, usize>` - Search over a sorted map for a key.
- `fn binary_search_by<'a, F>(self: &'a Self, f: F) -> Result<usize, usize>` - Search over a sorted map with a comparator function.
- `fn binary_search_by_key<'a, B, F>(self: &'a Self, b: &B, f: F) -> Result<usize, usize>` - Search over a sorted map with an extraction function.
- `fn is_sorted(self: &Self) -> bool` - Checks if the keys of this map are sorted.
- `fn is_sorted_by<'a, F>(self: &'a Self, cmp: F) -> bool` - Checks if this map is sorted using the given comparator function.
- `fn is_sorted_by_key<'a, F, T>(self: &'a Self, sort_key: F) -> bool` - Checks if this map is sorted using the given sort-key function.
- `fn partition_point<P>(self: &Self, pred: P) -> usize` - Returns the index of the partition point of a sorted map according to the given predicate
- `fn reverse(self: & mut Self)` - Reverses the order of the map's key-value pairs in place.
- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of all the key-value pairs in the map.
- `fn as_mut_slice(self: & mut Self) -> & mut Slice<K, V>` - Returns a mutable slice of all the key-value pairs in the map.
- `fn into_boxed_slice(self: Self) -> Box<Slice<K, V>>` - Converts into a boxed slice of all the key-value pairs in the map.
- `fn get_index(self: &Self, index: usize) -> Option<(&K, &V)>` - Get a key-value pair by index
- `fn get_index_mut(self: & mut Self, index: usize) -> Option<(&K, & mut V)>` - Get a key-value pair by index
- `fn get_index_entry(self: & mut Self, index: usize) -> Option<IndexedEntry<K, V>>` - Get an entry in the map by index for in-place manipulation.
- `fn get_disjoint_indices_mut<const N>(self: & mut Self, indices: [usize; N]) -> Result<[(&K, & mut V); N], GetDisjointMutError>` - Get an array of `N` key-value pairs by `N` indices
- `fn get_range<R>(self: &Self, range: R) -> Option<&Slice<K, V>>` - Returns a slice of key-value pairs in the given range of indices.
- `fn get_range_mut<R>(self: & mut Self, range: R) -> Option<& mut Slice<K, V>>` - Returns a mutable slice of key-value pairs in the given range of indices.
- `fn first(self: &Self) -> Option<(&K, &V)>` - Get the first key-value pair
- `fn first_mut(self: & mut Self) -> Option<(&K, & mut V)>` - Get the first key-value pair, with mutable access to the value
- `fn first_entry(self: & mut Self) -> Option<IndexedEntry<K, V>>` - Get the first entry in the map for in-place manipulation.
- `fn last(self: &Self) -> Option<(&K, &V)>` - Get the last key-value pair
- `fn last_mut(self: & mut Self) -> Option<(&K, & mut V)>` - Get the last key-value pair, with mutable access to the value
- `fn last_entry(self: & mut Self) -> Option<IndexedEntry<K, V>>` - Get the last entry in the map for in-place manipulation.
- `fn swap_remove_index(self: & mut Self, index: usize) -> Option<(K, V)>` - Remove the key-value pair by index
- `fn shift_remove_index(self: & mut Self, index: usize) -> Option<(K, V)>` - Remove the key-value pair by index
- `fn move_index(self: & mut Self, from: usize, to: usize)` - Moves the position of a key-value pair from one index to another
- `fn swap_indices(self: & mut Self, a: usize, b: usize)` - Swaps the position of two key-value pairs in the map.
- `fn insert(self: & mut Self, key: K, value: V) -> Option<V>` - Insert a key-value pair in the map.
- `fn insert_full(self: & mut Self, key: K, value: V) -> (usize, Option<V>)` - Insert a key-value pair in the map, and get their index.
- `fn insert_sorted(self: & mut Self, key: K, value: V) -> (usize, Option<V>)` - Insert a key-value pair in the map at its ordered position among sorted keys.
- `fn insert_sorted_by<F>(self: & mut Self, key: K, value: V, cmp: F) -> (usize, Option<V>)` - Insert a key-value pair in the map at its ordered position among keys
- `fn insert_sorted_by_key<B, F>(self: & mut Self, key: K, value: V, sort_key: F) -> (usize, Option<V>)` - Insert a key-value pair in the map at its ordered position
- `fn insert_before(self: & mut Self, index: usize, key: K, value: V) -> (usize, Option<V>)` - Insert a key-value pair in the map before the entry at the given index, or at the end.
- `fn shift_insert(self: & mut Self, index: usize, key: K, value: V) -> Option<V>` - Insert a key-value pair in the map at the given index.
- `fn replace_index(self: & mut Self, index: usize, key: K) -> Result<K, (usize, K)>` - Replaces the key at the given index. The new key does not need to be
- `fn entry(self: & mut Self, key: K) -> Entry<K, V>` - Get the given key's corresponding entry in the map for insertion and/or
- `fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as >::IntoIter, K, V, S>` - Creates a splicing iterator that replaces the specified range in the map
- `fn append<S2>(self: & mut Self, other: & mut IndexMap<K, V, S2>)` - Moves all key-value pairs from `other` into `self`, leaving `other` empty.
- `fn with_capacity_and_hasher(n: usize, hash_builder: S) -> Self` - Create a new map with capacity for `n` key-value pairs. (Does not
- `fn with_hasher(hash_builder: S) -> Self` - Create a new map with `hash_builder`.
- `fn capacity(self: &Self) -> usize` - Return the number of elements the map can hold without reallocating.
- `fn hasher(self: &Self) -> &S` - Return a reference to the map's `BuildHasher`.
- `fn len(self: &Self) -> usize` - Return the number of key-value pairs in the map.
- `fn is_empty(self: &Self) -> bool` - Returns true if the map contains no elements.
- `fn iter(self: &Self) -> Iter<K, V>` - Return an iterator over the key-value pairs of the map, in their order
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - Return an iterator over the key-value pairs of the map, in their order
- `fn keys(self: &Self) -> Keys<K, V>` - Return an iterator over the keys of the map, in their order
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Return an owning iterator over the keys of the map, in their order
- `fn values(self: &Self) -> Values<K, V>` - Return an iterator over the values of the map, in their order
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - Return an iterator over mutable references to the values of the map,
- `fn into_values(self: Self) -> IntoValues<K, V>` - Return an owning iterator over the values of the map, in their order
- `fn clear(self: & mut Self)` - Remove all key-value pairs in the map, while preserving its capacity.
- `fn truncate(self: & mut Self, len: usize)` - Shortens the map, keeping the first `len` elements and dropping the rest.
- `fn drain<R>(self: & mut Self, range: R) -> Drain<K, V>` - Clears the `IndexMap` in the given index range, returning those
- `fn extract_if<F, R>(self: & mut Self, range: R, pred: F) -> ExtractIf<K, V, F>` - Creates an iterator which uses a closure to determine if an element should be removed,
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the collection into two at the given index.
- `fn reserve(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more key-value pairs.
- `fn reserve_exact(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more key-value pairs, without over-allocating.
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Try to reserve capacity for `additional` more key-value pairs.
- `fn try_reserve_exact(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Try to reserve capacity for `additional` more key-value pairs, without over-allocating.
- `fn shrink_to_fit(self: & mut Self)` - Shrink the capacity of the map as much as possible.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrink the capacity of the map with a lower limit.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Return `true` if an equivalent to `key` exists in the map.
- `fn get<Q>(self: &Self, key: &Q) -> Option<&V>` - Return a reference to the stored value for `key`, if it is present,
- `fn get_key_value<Q>(self: &Self, key: &Q) -> Option<(&K, &V)>` - Return references to the stored key-value pair for the lookup `key`,
- `fn get_full<Q>(self: &Self, key: &Q) -> Option<(usize, &K, &V)>` - Return the index with references to the stored key-value pair for the
- `fn get_index_of<Q>(self: &Self, key: &Q) -> Option<usize>` - Return the item index for `key`, if it is present, else `None`.
- `fn get_mut<Q>(self: & mut Self, key: &Q) -> Option<& mut V>` - Return a mutable reference to the stored value for `key`,
- `fn get_key_value_mut<Q>(self: & mut Self, key: &Q) -> Option<(&K, & mut V)>` - Return a reference and mutable references to the stored key-value pair
- `fn get_full_mut<Q>(self: & mut Self, key: &Q) -> Option<(usize, &K, & mut V)>` - Return the index with a reference and mutable reference to the stored
- `fn get_disjoint_mut<Q, const N>(self: & mut Self, keys: [&Q; N]) -> [Option<& mut V>; N]` - Return the values for `N` keys.
- `fn remove<Q>(self: & mut Self, key: &Q) -> Option<V>` - Remove the key-value pair equivalent to `key` and return
- `fn remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(K, V)>` - Remove and return the key-value pair equivalent to `key`.
- `fn swap_remove<Q>(self: & mut Self, key: &Q) -> Option<V>` - Remove the key-value pair equivalent to `key` and return
- `fn swap_remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(K, V)>` - Remove and return the key-value pair equivalent to `key`.
- `fn swap_remove_full<Q>(self: & mut Self, key: &Q) -> Option<(usize, K, V)>` - Remove the key-value pair equivalent to `key` and return it and
- `fn shift_remove<Q>(self: & mut Self, key: &Q) -> Option<V>` - Remove the key-value pair equivalent to `key` and return
- `fn shift_remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(K, V)>` - Remove and return the key-value pair equivalent to `key`.
- `fn shift_remove_full<Q>(self: & mut Self, key: &Q) -> Option<(usize, K, V)>` - Remove the key-value pair equivalent to `key` and return it and

**Traits:** Eq

**Trait Implementations:**

- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeFrom<usize>) -> & mut <Self as >::Output`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Index**
  - `fn index(self: &Self, index: usize) -> &V` - Returns a reference to the value at the supplied `index`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, range: ops::RangeFull) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::Range<usize>) -> & mut <Self as >::Output`
- **RawEntryApiV1**
  - `fn raw_entry_v1(self: &Self) -> RawEntryBuilder<K, V, S>`
  - `fn raw_entry_mut_v1(self: & mut Self) -> RawEntryBuilderMut<K, V, S>`
- **Index**
  - `fn index(self: &Self, key: &Q) -> &V` - Returns a reference to the value corresponding to the supplied `key`.
- **PartialEq**
  - `fn eq(self: &Self, other: &IndexMap<K, V2, S2>) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: (Bound<usize>, Bound<usize>)) -> & mut <Self as >::Output`
- **Index**
  - `fn index(self: &Self, range: ops::RangeFrom<usize>) -> &<Self as >::Output`
- **Serialize**
  - `fn serialize<T>(self: &Self, serializer: T) -> Result<<T as >::Ok, <T as >::Error>`
- **From**
  - `fn from(arr: [(K, V); N]) -> Self` - # Examples
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **MutableKeys**
  - `fn get_full_mut2<Q>(self: & mut Self, key: &Q) -> Option<(usize, & mut K, & mut V)>`
  - `fn get_index_mut2(self: & mut Self, index: usize) -> Option<(& mut K, & mut V)>`
  - `fn iter_mut2(self: & mut Self) -> IterMut2<<Self as >::Key, <Self as >::Value>`
  - `fn retain2<F>(self: & mut Self, keep: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, other: &Self)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeToInclusive<usize>) -> & mut <Self as >::Output`
- **Index**
  - `fn index(self: &Self, range: ops::Range<usize>) -> &<Self as >::Output`
- **Default**
  - `fn default() -> Self` - Return an empty [`IndexMap`]
- **Index**
  - `fn index(self: &Self, range: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self` - Create an `IndexMap` from the sequence of key-value pairs in the
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeTo<usize>) -> & mut <Self as >::Output`
- **Extend**
  - `fn extend<I>(self: & mut Self, iterable: I)` - Extend the map with all key-value pairs in the iterable.
- **Index**
  - `fn index(self: &Self, range: ops::RangeToInclusive<usize>) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeInclusive<usize>) -> & mut <Self as >::Output`
- **Extend**
  - `fn extend<I>(self: & mut Self, iterable: I)` - Extend the map with all key-value pairs in the iterable.
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut V` - Returns a mutable reference to the value at the supplied `index`.
- **Index**
  - `fn index(self: &Self, range: ops::RangeTo<usize>) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeFull) -> & mut <Self as >::Output`
- **IntoDeserializer**
  - `fn into_deserializer(self: Self) -> <Self as >::Deserializer`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: &Q) -> & mut V` - Returns a mutable reference to the value corresponding to the supplied `key`.
- **Index**
  - `fn index(self: &Self, range: ops::RangeInclusive<usize>) -> &<Self as >::Output`



## Module: raw_entry_v1

Opt-in access to the experimental raw entry API.

This module is designed to mimic the raw entry API of [`HashMap`][std::collections::hash_map],
matching its unstable state as of Rust 1.75. See the tracking issue
[rust#56167](https://github.com/rust-lang/rust/issues/56167) for more details.

The trait [`RawEntryApiV1`] and the `_v1` suffix on its methods are meant to insulate this for
the future, in case later breaking changes are needed. If the standard library stabilizes its
`hash_raw_entry` feature (or some replacement), matching *inherent* methods will be added to
`IndexMap` without such an opt-in trait.



## Module: serde_seq

Functions to serialize and deserialize an [`IndexMap`] as an ordered sequence.

The default `serde` implementation serializes `IndexMap` as a normal map,
but there is no guarantee that serialization formats will preserve the order
of the key-value pairs. This module serializes `IndexMap` as a sequence of
`(key, value)` elements instead, in order.

This module may be used in a field attribute for derived implementations:

```
# use indexmap::IndexMap;
# use serde::{Deserialize, Serialize};
#[derive(Deserialize, Serialize)]
struct Data {
    #[serde(with = "indexmap::map::serde_seq")]
    map: IndexMap<i32, u64>,
    // ...
}
```



