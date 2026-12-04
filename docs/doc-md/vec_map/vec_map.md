**vec_map**

# Module: vec_map

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator over the key-value pairs of a map.
- [`IntoIter`](#intoiter) - A consuming iterator over the key-value pairs of a map.
- [`Iter`](#iter) - An iterator over the key-value pairs of a map.
- [`IterMut`](#itermut) - An iterator over the key-value pairs of a map, with the
- [`Keys`](#keys) - An iterator over the keys of a map.
- [`OccupiedEntry`](#occupiedentry) - An occupied Entry.
- [`VacantEntry`](#vacantentry) - A vacant Entry.
- [`Values`](#values) - An iterator over the values of a map.
- [`ValuesMut`](#valuesmut) - An iterator over the values of a map.
- [`VecMap`](#vecmap) - A map optimized for small integer keys.

**Enums**

- [`Entry`](#entry) - A view into a single entry in a map, which may either be vacant or occupied.

---

## vec_map::Drain

*Struct*

A draining iterator over the key-value pairs of a map.

**Generic Parameters:**
- 'a
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, V)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## vec_map::Entry

*Enum*

A view into a single entry in a map, which may either be vacant or occupied.

**Generic Parameters:**
- 'a
- V

**Variants:**
- `Vacant(VacantEntry<'a, V>)` - A vacant Entry
- `Occupied(OccupiedEntry<'a, V>)` - An occupied Entry

**Methods:**

- `fn or_insert(self: Self, default: V) -> &'a  mut V` - Ensures a value is in the entry by inserting the default if empty, and
- `fn or_insert_with<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting the result of the default



## vec_map::IntoIter

*Struct*

A consuming iterator over the key-value pairs of a map.

**Generic Parameters:**
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, V)>`



## vec_map::Iter

*Struct*

An iterator over the key-value pairs of a map.

**Generic Parameters:**
- 'a
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, &'a V)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, &'a V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Iter<'a, V>`



## vec_map::IterMut

*Struct*

An iterator over the key-value pairs of a map, with the
values being mutable.

**Generic Parameters:**
- 'a
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, &'a  mut V)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, &'a  mut V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## vec_map::Keys

*Struct*

An iterator over the keys of a map.

**Generic Parameters:**
- 'a
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<usize>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Keys<'a, V>`



## vec_map::OccupiedEntry

*Struct*

An occupied Entry.

**Generic Parameters:**
- 'a
- V

**Methods:**

- `fn get(self: &Self) -> &V` - Gets a reference to the value in the entry.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the value in the entry.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts the entry into a mutable reference to its value.
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry with the OccupiedEntry's key,
- `fn remove(self: Self) -> V` - Takes the value of the entry out of the map, and returns it.



## vec_map::VacantEntry

*Struct*

A vacant Entry.

**Generic Parameters:**
- 'a
- V

**Methods:**

- `fn insert(self: Self, value: V) -> &'a  mut V` - Sets the value of the entry with the VacantEntry's key,



## vec_map::Values

*Struct*

An iterator over the values of a map.

**Generic Parameters:**
- 'a
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<&'a V>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Values<'a, V>`



## vec_map::ValuesMut

*Struct*

An iterator over the values of a map.

**Generic Parameters:**
- 'a
- V

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<&'a  mut V>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## vec_map::VecMap

*Struct*

A map optimized for small integer keys.

# Examples

```
use vec_map::VecMap;

let mut months = VecMap::new();
months.insert(1, "Jan");
months.insert(2, "Feb");
months.insert(3, "Mar");

if !months.contains_key(12) {
    println!("The end is near!");
}

assert_eq!(months.get(1), Some(&"Jan"));

if let Some(value) = months.get_mut(3) {
    *value = "Venus";
}

assert_eq!(months.get(3), Some(&"Venus"));

// Print out all months
for (key, value) in &months {
    println!("month {} is {}", key, value);
}

months.clear();
assert!(months.is_empty());
```

**Generic Parameters:**
- V

**Methods:**

- `fn new() -> Self` - Creates an empty `VecMap`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `VecMap` with space for at least `capacity`
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the `VecMap` can hold without
- `fn reserve_len(self: & mut Self, len: usize)` - Reserves capacity for the given `VecMap` to contain `len` distinct keys.
- `fn reserve_len_exact(self: & mut Self, len: usize)` - Reserves the minimum capacity for the given `VecMap` to contain `len` distinct keys.
- `fn shrink_to_fit(self: & mut Self)` - Trims the `VecMap` of any excess capacity.
- `fn keys(self: &Self) -> Keys<V>` - Returns an iterator visiting all keys in ascending order of the keys.
- `fn values(self: &Self) -> Values<V>` - Returns an iterator visiting all values in ascending order of the keys.
- `fn values_mut(self: & mut Self) -> ValuesMut<V>` - Returns an iterator visiting all values in ascending order of the keys.
- `fn iter(self: &Self) -> Iter<V>` - Returns an iterator visiting all key-value pairs in ascending order of the keys.
- `fn iter_mut(self: & mut Self) -> IterMut<V>` - Returns an iterator visiting all key-value pairs in ascending order of the keys,
- `fn append(self: & mut Self, other: & mut Self)` - Moves all elements from `other` into the map while overwriting existing keys.
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the collection into two at the given key.
- `fn drain(self: & mut Self) -> Drain<V>` - Returns an iterator visiting all key-value pairs in ascending order of
- `fn len(self: &Self) -> usize` - Returns the number of elements in the map.
- `fn is_empty(self: &Self) -> bool` - Returns true if the map contains no elements.
- `fn clear(self: & mut Self)` - Clears the map, removing all key-value pairs.
- `fn get(self: &Self, key: usize) -> Option<&V>` - Returns a reference to the value corresponding to the key.
- `fn contains_key(self: &Self, key: usize) -> bool` - Returns true if the map contains a value for the specified key.
- `fn get_mut(self: & mut Self, key: usize) -> Option<& mut V>` - Returns a mutable reference to the value corresponding to the key.
- `fn insert(self: & mut Self, key: usize, value: V) -> Option<V>` - Inserts a key-value pair into the map. If the key already had a value
- `fn remove(self: & mut Self, key: usize) -> Option<V>` - Removes a key from the map, returning the value at the key if the key
- `fn entry(self: & mut Self, key: usize) -> Entry<V>` - Gets the given key's corresponding entry in the map for in-place manipulation.
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, i: usize) -> & mut V`
- **Index**
  - `fn index(self: &Self, i: &usize) -> &V`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Index**
  - `fn index(self: &Self, i: usize) -> &V`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, i: &usize) -> & mut V`
- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<T>` - Returns an iterator visiting all key-value pairs in ascending order of



