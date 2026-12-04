**weak_table > weak_weak_hash_map**

# Module: weak_weak_hash_map

## Contents

**Structs**

- [`Drain`](#drain) - An iterator that consumes the values of a weak hash map, leaving it empty.
- [`ExtractIf`](#extractif) - An iterator that removes members that match a given predicate.
- [`IntoIter`](#intoiter) - An iterator that consumes a weak hash map, leaving it empty.
- [`IntoKeys`](#intokeys) - A consuming iterator that returns only keys, and discards values.
- [`IntoValues`](#intovalues) - A consuming iterator that returns only values, and discards keys.
- [`Iter`](#iter) - An iterator over the keys and values of the weak hash map.
- [`Keys`](#keys) - An iterator over the keys of the weak hash map.
- [`OccupiedEntry`](#occupiedentry) - An occupied entry, which can be removed, modified, or viewed.
- [`VacantEntry`](#vacantentry) - A vacant entry, which can be inserted in or viewed.
- [`Values`](#values) - An iterator over the values of the weak hash map.

**Enums**

- [`Entry`](#entry) - Represents an entry in the table which may be occupied or vacant.

---

## weak_table::weak_weak_hash_map::Drain

*Struct*

An iterator that consumes the values of a weak hash map, leaving it empty.

Once this iterator is dropped, all values are removed from the map,
whether the iterator itself was drained or not.

**Generic Parameters:**
- 'a
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## weak_table::weak_weak_hash_map::Entry

*Enum*

Represents an entry in the table which may be occupied or vacant.

**Generic Parameters:**
- 'a
- K
- V

**Variants:**
- `Occupied(OccupiedEntry<'a, K, V>)` - An occupied entry.
- `Vacant(VacantEntry<'a, K, V>)` - A vacant entry.

**Methods:**

- `fn or_insert(self: Self, default: <V as >::Strong) -> <V as >::Strong` - Ensures a value is in the entry by inserting a default value
- `fn or_insert_with<F>(self: Self, default: F) -> <V as >::Strong` - Ensures a value is in the entry by inserting the result of the
- `fn or_insert_with_key<F>(self: Self, default: F) -> <V as >::Strong` - Ensures that a value is in the entry by inserting the result of calling the
- `fn key(self: &Self) -> &<K as >::Strong` - Returns a reference to this entry's key.
- `fn insert_entry(self: Self, value: <V as >::Strong) -> OccupiedEntry<'a, K, V>` - Inserts a value into this entry, and returns an [`OccupiedEntry`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## weak_table::weak_weak_hash_map::ExtractIf

*Struct*

An iterator that removes members that match a given predicate.

**Generic Parameters:**
- 'a
- K
- V
- F

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::weak_weak_hash_map::IntoIter

*Struct*

An iterator that consumes a weak hash map, leaving it empty.

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::weak_weak_hash_map::IntoKeys

*Struct*

A consuming iterator that returns only keys, and discards values.

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::weak_weak_hash_map::IntoValues

*Struct*

A consuming iterator that returns only values, and discards keys.

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::weak_weak_hash_map::Iter

*Struct*

An iterator over the keys and values of the weak hash map.

**Generic Parameters:**
- 'a
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::weak_weak_hash_map::Keys

*Struct*

An iterator over the keys of the weak hash map.

**Generic Parameters:**
- 'a
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## weak_table::weak_weak_hash_map::OccupiedEntry

*Struct*

An occupied entry, which can be removed, modified, or viewed.

**Generic Parameters:**
- 'a
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn key(self: &Self) -> &<K as >::Strong` - Gets a reference to the key held by the entry.
- `fn remove_entry(self: Self) -> (<K as >::Strong, <V as >::Strong)` - Takes ownership of the key and value, removing them from the map.
- `fn get(self: &Self) -> &<V as >::Strong` - Gets a reference to the value in the entry.
- `fn get_strong(self: &Self) -> <V as >::Strong` - Gets a clone of the reference to the value in the entry.
- `fn insert(self: & mut Self, value: <V as >::Strong) -> <V as >::Strong` - Replaces the value in the entry with the given value.
- `fn remove(self: Self) -> <V as >::Strong` - Removes the entry, returning the value.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## weak_table::weak_weak_hash_map::VacantEntry

*Struct*

A vacant entry, which can be inserted in or viewed.

**Generic Parameters:**
- 'a
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn key(self: &Self) -> &<K as >::Strong` - Gets a reference to the key that would be used when inserting a
- `fn into_key(self: Self) -> <K as >::Strong` - Returns an owned reference to the key.
- `fn insert(self: Self, value: <V as >::Strong) -> <V as >::Strong` - Inserts the key and value into the map, returning the same value.
- `fn insert_entry(self: Self, value: <V as >::Strong) -> OccupiedEntry<'a, K, V>` - Inserts the key and value into the map, returning an `OccupiedEntry`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## weak_table::weak_weak_hash_map::Values

*Struct*

An iterator over the values of the weak hash map.

**Generic Parameters:**
- 'a
- K
- V

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



