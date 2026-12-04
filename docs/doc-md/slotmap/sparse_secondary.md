**slotmap > sparse_secondary**

# Module: sparse_secondary

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator for [`SparseSecondaryMap`].
- [`IntoIter`](#intoiter) - An iterator that moves key-value pairs out of a [`SparseSecondaryMap`].
- [`Iter`](#iter) - An iterator over the key-value pairs in a [`SparseSecondaryMap`].
- [`IterMut`](#itermut) - A mutable iterator over the key-value pairs in a [`SparseSecondaryMap`].
- [`Keys`](#keys) - An iterator over the keys in a [`SparseSecondaryMap`].
- [`OccupiedEntry`](#occupiedentry) - A view into a occupied entry in a [`SparseSecondaryMap`]. It is part of the
- [`SparseSecondaryMap`](#sparsesecondarymap) - Sparse secondary map, associate data with previously stored elements in a
- [`VacantEntry`](#vacantentry) - A view into a vacant entry in a [`SparseSecondaryMap`]. It is part of the
- [`Values`](#values) - An iterator over the values in a [`SparseSecondaryMap`].
- [`ValuesMut`](#valuesmut) - A mutable iterator over the values in a [`SparseSecondaryMap`].

**Enums**

- [`Entry`](#entry) - A view into a single entry in a [`SparseSecondaryMap`], which may either be

---

## slotmap::sparse_secondary::Drain

*Struct*

A draining iterator for [`SparseSecondaryMap`].

This iterator is created by [`SparseSecondaryMap::drain`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## slotmap::sparse_secondary::Entry

*Enum*

A view into a single entry in a [`SparseSecondaryMap`], which may either be
vacant or occupied.

This `enum` is constructed using [`SparseSecondaryMap::entry`].

**Generic Parameters:**
- 'a
- K
- V

**Variants:**
- `Occupied(OccupiedEntry<'a, K, V>)` - An occupied entry.
- `Vacant(VacantEntry<'a, K, V>)` - A vacant entry.

**Methods:**

- `fn or_insert(self: Self, default: V) -> &'a  mut V` - Ensures a value is in the entry by inserting the default if empty, and
- `fn or_insert_with<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting the result of the default
- `fn key(self: &Self) -> K` - Returns this entry's key.
- `fn and_modify<F>(self: Self, f: F) -> Self` - Provides in-place mutable access to an occupied entry before any
- `fn or_default(self: Self) -> &'a  mut V` - Ensures a value is in the entry by inserting the default value if empty,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::IntoIter

*Struct*

An iterator that moves key-value pairs out of a [`SparseSecondaryMap`].

This iterator is created by calling the `into_iter` method on [`SparseSecondaryMap`],
provided by the [`IntoIterator`] trait.

**Generic Parameters:**
- K
- V

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::Iter

*Struct*

An iterator over the key-value pairs in a [`SparseSecondaryMap`].

This iterator is created by [`SparseSecondaryMap::iter`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, &'a V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::IterMut

*Struct*

A mutable iterator over the key-value pairs in a [`SparseSecondaryMap`].

This iterator is created by [`SparseSecondaryMap::iter_mut`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, &'a  mut V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::Keys

*Struct*

An iterator over the keys in a [`SparseSecondaryMap`].

This iterator is created by [`SparseSecondaryMap::keys`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## slotmap::sparse_secondary::OccupiedEntry

*Struct*

A view into a occupied entry in a [`SparseSecondaryMap`]. It is part of the
[`Entry`] enum.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn key(self: &Self) -> K` - Returns this entry's key.
- `fn remove_entry(self: Self) -> (K, V)` - Removes the entry from the slot map and returns the key and value.
- `fn get(self: &Self) -> &V` - Gets a reference to the value in the entry.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the value in the entry.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts the [`OccupiedEntry`] into a mutable reference to the value in
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry, and returns the entry's old value.
- `fn remove(self: Self) -> V` - Takes the value out of the entry, and returns it.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::SparseSecondaryMap

*Struct*

Sparse secondary map, associate data with previously stored elements in a
slot map.

A [`SparseSecondaryMap`] allows you to efficiently store additional
information for each element in a slot map. You can have multiple secondary
maps per slot map, but not multiple slot maps per secondary map. It is safe
but unspecified behavior if you use keys from multiple different slot maps
in the same [`SparseSecondaryMap`].

A [`SparseSecondaryMap`] does not leak memory even if you never remove
elements. In return, when you remove a key from the primary slot map, after
any insert the space associated with the removed element may be reclaimed.
Don't expect the values associated with a removed key to stick around after
an insertion has happened!

Unlike [`SecondaryMap`], the [`SparseSecondaryMap`] is backed by a
[`HashMap`]. This means its access times are higher, but it uses less memory
and iterates faster if there are only a few elements of the slot map in the
secondary map. If most or all of the elements in a slot map are also found
in the secondary map, use a [`SecondaryMap`] instead.

The current implementation of [`SparseSecondaryMap`] requires [`std`] and is
thus not available in `no_std` environments.

[`SecondaryMap`]: crate::SecondaryMap
[`HashMap`]: std::collections::HashMap

Example usage:

```
# use slotmap::*;
let mut players = SlotMap::new();
let mut health = SparseSecondaryMap::new();
let mut ammo = SparseSecondaryMap::new();

let alice = players.insert("alice");
let bob = players.insert("bob");

for p in players.keys() {
    health.insert(p, 100);
    ammo.insert(p, 30);
}

// Alice attacks Bob with all her ammo!
health[bob] -= ammo[alice] * 3;
ammo[alice] = 0;
```

**Generic Parameters:**
- K
- V
- S

**Methods:**

- `fn new() -> Self` - Constructs a new, empty [`SparseSecondaryMap`].
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty [`SparseSecondaryMap`] with the given capacity of slots.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty [`SparseSecondaryMap`] which will use the given hash
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty [`SparseSecondaryMap`] with the given capacity of slots,
- `fn len(self: &Self) -> usize` - Returns the number of elements in the secondary map.
- `fn is_empty(self: &Self) -> bool` - Returns if the secondary map is empty.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the [`SparseSecondaryMap`] can hold without
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more slots in the
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more slots in the
- `fn contains_key(self: &Self, key: K) -> bool` - Returns [`true`] if the secondary map contains `key`.
- `fn insert(self: & mut Self, key: K, value: V) -> Option<V>` - Inserts a value into the secondary map at the given `key`. Can silently
- `fn remove(self: & mut Self, key: K) -> Option<V>` - Removes a key from the secondary map, returning the value at the key if
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.
- `fn clear(self: & mut Self)` - Clears the secondary map. Keeps the allocated memory for reuse.
- `fn drain(self: & mut Self) -> Drain<K, V>` - Clears the slot map, returning all key-value pairs in an arbitrary order
- `fn get(self: &Self, key: K) -> Option<&V>` - Returns a reference to the value corresponding to the key.
- `fn get_unchecked(self: &Self, key: K) -> &V` - Returns a reference to the value corresponding to the key without
- `fn get_mut(self: & mut Self, key: K) -> Option<& mut V>` - Returns a mutable reference to the value corresponding to the key.
- `fn get_unchecked_mut(self: & mut Self, key: K) -> & mut V` - Returns a mutable reference to the value corresponding to the key
- `fn get_disjoint_mut<const N>(self: & mut Self, keys: [K; N]) -> Option<[& mut V; N]>` - Returns mutable references to the values corresponding to the given
- `fn get_disjoint_unchecked_mut<const N>(self: & mut Self, keys: [K; N]) -> [& mut V; N]` - Returns mutable references to the values corresponding to the given
- `fn iter(self: &Self) -> Iter<K, V>` - An iterator visiting all key-value pairs in an arbitrary order. The
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - An iterator visiting all key-value pairs in an arbitrary order, with
- `fn keys(self: &Self) -> Keys<K, V>` - An iterator visiting all keys in an arbitrary order. The iterator
- `fn values(self: &Self) -> Values<K, V>` - An iterator visiting all values in an arbitrary order. The iterator
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - An iterator visiting all values mutably in an arbitrary order. The
- `fn entry(self: & mut Self, key: K) -> Option<Entry<K, V>>` - Gets the given key's corresponding [`Entry`] in the map for in-place

**Traits:** Eq

**Trait Implementations:**

- **IndexMut**
  - `fn index_mut(self: & mut Self, key: K) -> & mut V`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Index**
  - `fn index(self: &Self, key: K) -> &V`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## slotmap::sparse_secondary::VacantEntry

*Struct*

A view into a vacant entry in a [`SparseSecondaryMap`]. It is part of the
[`Entry`] enum.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn key(self: &Self) -> K` - Gets the key that would be used when inserting a value through the
- `fn insert(self: Self, value: V) -> &'a  mut V` - Sets the value of the entry with the [`VacantEntry`]'s key, and returns

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::Values

*Struct*

An iterator over the values in a [`SparseSecondaryMap`].

This iterator is created by [`SparseSecondaryMap::values`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::sparse_secondary::ValuesMut

*Struct*

A mutable iterator over the values in a [`SparseSecondaryMap`].

This iterator is created by [`SparseSecondaryMap::values_mut`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



