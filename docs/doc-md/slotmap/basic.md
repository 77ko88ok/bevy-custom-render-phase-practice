**slotmap > basic**

# Module: basic

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator for [`SlotMap`].
- [`IntoIter`](#intoiter) - An iterator that moves key-value pairs out of a [`SlotMap`].
- [`Iter`](#iter) - An iterator over the key-value pairs in a [`SlotMap`].
- [`IterMut`](#itermut) - A mutable iterator over the key-value pairs in a [`SlotMap`].
- [`Keys`](#keys) - An iterator over the keys in a [`SlotMap`].
- [`SlotMap`](#slotmap) - Slot map, storage with stable unique keys.
- [`Values`](#values) - An iterator over the values in a [`SlotMap`].
- [`ValuesMut`](#valuesmut) - A mutable iterator over the values in a [`SlotMap`].

---

## slotmap::basic::Drain

*Struct*

A draining iterator for [`SlotMap`].

This iterator is created by [`SlotMap::drain`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## slotmap::basic::IntoIter

*Struct*

An iterator that moves key-value pairs out of a [`SlotMap`].

This iterator is created by calling the `into_iter` method on [`SlotMap`],
provided by the [`IntoIterator`] trait.

**Generic Parameters:**
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::basic::Iter

*Struct*

An iterator over the key-value pairs in a [`SlotMap`].

This iterator is created by [`SlotMap::iter`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, &'a V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## slotmap::basic::IterMut

*Struct*

A mutable iterator over the key-value pairs in a [`SlotMap`].

This iterator is created by [`SlotMap::iter_mut`].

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



## slotmap::basic::Keys

*Struct*

An iterator over the keys in a [`SlotMap`].

This iterator is created by [`SlotMap::keys`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::basic::SlotMap

*Struct*

Slot map, storage with stable unique keys.

See [crate documentation](crate) for more details.

**Generic Parameters:**
- K
- V

**Methods:**

- `fn with_key() -> Self` - Constructs a new, empty [`SlotMap`] with a custom key type.
- `fn with_capacity_and_key(capacity: usize) -> Self` - Creates an empty [`SlotMap`] with the given capacity and a custom key
- `fn len(self: &Self) -> usize` - Returns the number of elements in the slot map.
- `fn is_empty(self: &Self) -> bool` - Returns if the slot map is empty.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the [`SlotMap`] can hold without
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be
- `fn contains_key(self: &Self, key: K) -> bool` - Returns [`true`] if the slot map contains `key`.
- `fn insert(self: & mut Self, value: V) -> K` - Inserts a value into the slot map. Returns a unique key that can be used
- `fn insert_with_key<F>(self: & mut Self, f: F) -> K` - Inserts a value given by `f` into the slot map. The key where the
- `fn try_insert_with_key<F, E>(self: & mut Self, f: F) -> Result<K, E>` - Inserts a value given by `f` into the slot map. The key where the
- `fn remove(self: & mut Self, key: K) -> Option<V>` - Removes a key from the slot map, returning the value at the key if the
- `fn detach(self: & mut Self, key: K) -> Option<V>` - Temporarily removes a key from the slot map, returning the value at the
- `fn reattach(self: & mut Self, detached_key: K, value: V)` - Reattaches a previously detached key with a new value. See
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.
- `fn clear(self: & mut Self)` - Clears the slot map. Keeps the allocated memory for reuse.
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
- `fn new() -> Self` - Constructs a new, empty [`SlotMap`].
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty [`SlotMap`] with the given capacity.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Index**
  - `fn index(self: &Self, key: K) -> &V`
- **Default**
  - `fn default() -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: K) -> & mut V`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## slotmap::basic::Values

*Struct*

An iterator over the values in a [`SlotMap`].

This iterator is created by [`SlotMap::values`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## slotmap::basic::ValuesMut

*Struct*

A mutable iterator over the values in a [`SlotMap`].

This iterator is created by [`SlotMap::values_mut`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



