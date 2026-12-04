**slotmap > dense**

# Module: dense

## Contents

**Structs**

- [`DenseSlotMap`](#denseslotmap) - Dense slot map, storage with stable unique keys.
- [`Drain`](#drain) - A draining iterator for [`DenseSlotMap`].
- [`IntoIter`](#intoiter) - An iterator that moves key-value pairs out of a [`DenseSlotMap`].
- [`Iter`](#iter) - An iterator over the key-value pairs in a [`DenseSlotMap`].
- [`IterMut`](#itermut) - A mutable iterator over the key-value pairs in a [`DenseSlotMap`].
- [`Keys`](#keys) - An iterator over the keys in a [`DenseSlotMap`].
- [`Values`](#values) - An iterator over the values in a [`DenseSlotMap`].
- [`ValuesMut`](#valuesmut) - A mutable iterator over the values in a [`DenseSlotMap`].

---

## slotmap::dense::DenseSlotMap

*Struct*

Dense slot map, storage with stable unique keys.

See [crate documentation](crate) for more details.

**Generic Parameters:**
- K
- V

**Methods:**

- `fn with_key() -> Self` - Constructs a new, empty [`DenseSlotMap`] with a custom key type.
- `fn with_capacity_and_key(capacity: usize) -> Self` - Creates an empty [`DenseSlotMap`] with the given capacity and a custom key
- `fn len(self: &Self) -> usize` - Returns the number of elements in the slot map.
- `fn is_empty(self: &Self) -> bool` - Returns if the slot map is empty.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the [`DenseSlotMap`] can hold without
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
- `fn keys_as_slice(self: &Self) -> &[K]` - Returns a slice containing all keys in the slot map in an arbitrary
- `fn values_as_slice(self: &Self) -> &[V]` - Returns a slice containing all values in the slot map in an arbitrary
- `fn values_as_mut_slice(self: & mut Self) -> & mut [V]` - Returns a mutable slice containing all values in the slot map in
- `fn as_slices(self: &Self) -> (&[K], &[V])` - Returns slices containing all keys and values in the slot map in an
- `fn as_mut_slices(self: & mut Self) -> (&[K], & mut [V])` - Returns slices containing all keys and values in the slot map in an
- `fn new() -> Self` - Construct a new, empty [`DenseSlotMap`].
- `fn with_capacity(capacity: usize) -> DenseSlotMap<DefaultKey, V>` - Creates an empty [`DenseSlotMap`] with the given capacity.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: K) -> & mut V`
- **Default**
  - `fn default() -> Self`
- **Index**
  - `fn index(self: &Self, key: K) -> &V`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## slotmap::dense::Drain

*Struct*

A draining iterator for [`DenseSlotMap`].

This iterator is created by [`DenseSlotMap::drain`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::dense::IntoIter

*Struct*

An iterator that moves key-value pairs out of a [`DenseSlotMap`].

This iterator is created by calling the `into_iter` method on [`DenseSlotMap`],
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



## slotmap::dense::Iter

*Struct*

An iterator over the key-value pairs in a [`DenseSlotMap`].

This iterator is created by [`DenseSlotMap::iter`].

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



## slotmap::dense::IterMut

*Struct*

A mutable iterator over the key-value pairs in a [`DenseSlotMap`].

This iterator is created by [`DenseSlotMap::iter_mut`].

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



## slotmap::dense::Keys

*Struct*

An iterator over the keys in a [`DenseSlotMap`].

This iterator is created by [`DenseSlotMap::keys`].

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## slotmap::dense::Values

*Struct*

An iterator over the values in a [`DenseSlotMap`].

This iterator is created by [`DenseSlotMap::values`].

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



## slotmap::dense::ValuesMut

*Struct*

A mutable iterator over the values in a [`DenseSlotMap`].

This iterator is created by [`DenseSlotMap::values_mut`].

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



