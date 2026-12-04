**weak_table**

# Module: weak_table

## Contents

**Modules**

- [`ptr_weak_hash_set`](#ptr_weak_hash_set) - A hash set where the elements are held by weak pointers and compared by pointer.
- [`ptr_weak_key_hash_map`](#ptr_weak_key_hash_map) - A hash map where the keys are held by weak pointers and compared by pointer.
- [`ptr_weak_weak_hash_map`](#ptr_weak_weak_hash_map) - A hash map where the keys and values are both held by weak pointers, and keys are compared by
- [`traits`](#traits) - Traits for describing strong and weak pointers and their use as elements and keys.
- [`weak_hash_set`](#weak_hash_set) - A hash set where the elements are held by weak pointers and compared by value.
- [`weak_key_hash_map`](#weak_key_hash_map) - A hash map where the keys are held by weak pointers and compared by key value.
- [`weak_value_hash_map`](#weak_value_hash_map) - A hash map where the values are held by weak pointers.
- [`weak_weak_hash_map`](#weak_weak_hash_map) - A hash map where the keys and values are both held by weak pointers, and keys are compared by

**Structs**

- [`PtrWeakHashSet`](#ptrweakhashset) - A hash set with weak elements, hashed on element pointer.
- [`PtrWeakKeyHashMap`](#ptrweakkeyhashmap) - A hash map with weak keys, hashed on key pointer.
- [`PtrWeakWeakHashMap`](#ptrweakweakhashmap) - A hash map with weak keys and weak values, hashed on key pointer.
- [`WeakHashSet`](#weakhashset) - A hash set with weak elements, hashed on element value.
- [`WeakKeyHashMap`](#weakkeyhashmap) - A hash map with weak keys, hashed on key value.
- [`WeakValueHashMap`](#weakvaluehashmap) - A hash map with weak values.
- [`WeakWeakHashMap`](#weakweakhashmap) - A hash map with weak keys and weak values, hashed on key value.

**Enums**

- [`TryReserveError`](#tryreserveerror) - An error that can occur during a `try_reserve` method.

---

## weak_table::PtrWeakHashSet

*Struct*

A hash set with weak elements, hashed on element pointer.

When a weak pointer expires, its mapping is lazily removed.

**Generic Parameters:**
- T
- S

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> Iter<T>` - Gets an iterator over the elements of this set.
- `fn drain(self: & mut Self) -> Drain<T>` - Gets a draining iterator, which removes all the elements but retains the storage.
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, T, F>` - Gets an iterator that removes and returns elements matching a given predicate.
- `fn hasher(self: &Self) -> &S` - Returns a reference to the set's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the set can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the set empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the set.
- `fn remove_expired(self: & mut Self)` - Removes all elements whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional elements.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of elements.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` elements.
- `fn contains(self: &Self, key: &<T as >::Strong) -> bool` - Returns true if the set contains the specified key.
- `fn insert(self: & mut Self, key: <T as >::Strong) -> bool` - Unconditionally inserts `key` into this set,
- `fn remove(self: & mut Self, key: &<T as >::Strong) -> bool` - Removes the element matching the given key, if it exists.
- `fn retain<F>(self: & mut Self, f: F)` - Removes all elements not satisfying the given predicate.
- `fn is_subset<S1>(self: &Self, other: &PtrWeakHashSet<T, S1>) -> bool` - Is self a subset of other?
- `fn intersection<'a>(self: &'a Self, other: &'a PtrWeakHashSet<T, S>) -> Intersection<'a, T, S>` - Returns an iterator that computes the intersection of this set
- `fn difference<'a>(self: &'a Self, other: &'a PtrWeakHashSet<T, S>) -> Difference<'a, T, S>` - Returns an iterator that computes the difference of this set
- `fn union<'a>(self: &'a Self, other: &'a PtrWeakHashSet<T, S>) -> Union<'a, T, S>` - Returns an iterator over that computes the union of this set and
- `fn symmetric_difference<'a>(self: &'a Self, other: &'a PtrWeakHashSet<T, S>) -> SymmetricDifference<'a, T, S>` - Returns an iterator over that computes the symmetric difference of
- `fn is_superset(self: &Self, other: &PtrWeakHashSet<T, S>) -> bool` - Returns true if every element of `other` is a also a member
- `fn is_disjoint(self: &Self, other: &PtrWeakHashSet<T, S>) -> bool` - Returns true if this set has no members in common with `other`.
- `fn new() -> Self` - Creates an empty `PtrWeakHashSet`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `PtrWeakHashSet` with the given capacity.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `PtrWeakHashSet` with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `PtrWeakHashSet` with the given capacity and hasher.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: [<T as >::Strong; N]) -> Self` - Converts an array of elements into a set.
- **PartialEq**
  - `fn eq(self: &Self, other: &PtrWeakHashSet<T, S1>) -> bool`



## weak_table::PtrWeakKeyHashMap

*Struct*

A hash map with weak keys, hashed on key pointer.

When a weak pointer expires, its mapping is lazily removed.

# Examples

```
use weak_table::PtrWeakKeyHashMap;
use std::rc::{Rc, Weak};
# fn x() {
# type PtrWeakKeyHashMap<T, U> = weak_table::PtrWeakKeyHashMap<T, U, ahash::RandomState>;

type Table = PtrWeakKeyHashMap<Weak<str>, usize>;

let mut map = Table::default();
let a = Rc::<str>::from("hello");
let b = Rc::<str>::from("hello");

map.insert(a.clone(), 5);

assert_eq!( map.get(&a), Some(&5) );
assert_eq!( map.get(&b), None );

map.insert(b.clone(), 7);

assert_eq!( map.get(&a), Some(&5) );
assert_eq!( map.get(&b), Some(&7) );
}
x();
```

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> Iter<ByPtr<K>, V>` - Gets an iterator over the keys and values.
- `fn keys(self: &Self) -> Keys<ByPtr<K>, V>` - Gets an iterator over the keys.
- `fn values(self: &Self) -> Values<ByPtr<K>, V>` - Gets an iterator over the values.
- `fn iter_mut(self: & mut Self) -> IterMut<ByPtr<K>, V>` - Gets an iterator over the keys and mutable values.
- `fn values_mut(self: & mut Self) -> ValuesMut<ByPtr<K>, V>` - Gets an iterator over the mutable values.
- `fn drain(self: & mut Self) -> Drain<ByPtr<K>, V>` - Gets a draining iterator, which removes all the values but retains the storage.
- `fn into_keys(self: Self) -> IntoKeys<ByPtr<K>, V>` - Returns an iterator that owns and consumes this map,
- `fn into_values(self: Self) -> IntoValues<ByPtr<K>, V>` - Returns an iterator that owns and consumes this map,
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, ByPtr<K>, V, F>` - Gets an iterator that removes and returns elements matching a given predicate.
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the map empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the map.
- `fn remove_expired(self: & mut Self)` - Removes all mappings whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional mappings.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of mappings.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` mappings.
- `fn entry(self: & mut Self, key: <K as >::Strong) -> Entry<ByPtr<K>, V>` - The proportion of buckets that
- `fn get(self: &Self, key: &<K as >::Strong) -> Option<&V>` - Returns a reference to the value corresponding to the key.
- `fn contains_key(self: &Self, key: &<K as >::Strong) -> bool` - Returns true if the map contains the specified key.
- `fn get_mut(self: & mut Self, key: &<K as >::Strong) -> Option<& mut V>` - Returns a mutable reference to the value corresponding to the key.
- `fn get_disjoint_mut<const N>(self: & mut Self, ks: [&<K as >::Strong; N]) -> [Option<& mut V>; N]` - Looks up mutable references to the values corresponding to several keys
- `fn insert(self: & mut Self, key: <K as >::Strong, value: V) -> Option<V>` - Unconditionally inserts the value, returning the old value if already present. Does not
- `fn remove(self: & mut Self, key: &<K as >::Strong) -> Option<V>` - Removes the entry with the given key, if it exists, and returns the value.
- `fn retain<F>(self: & mut Self, f: F)` - Removes all mappings not satisfying the given predicate.
- `fn submap_with<F, S1, V1>(self: &Self, other: &PtrWeakKeyHashMap<K, V1, S1>, value_equal: F) -> bool` - Is this map a submap of the other, using the given value comparison.
- `fn is_submap<V1, S1>(self: &Self, other: &PtrWeakKeyHashMap<K, V1, S1>) -> bool` - Is self a submap of other?
- `fn domain_is_subset<V1, S1>(self: &Self, other: &PtrWeakKeyHashMap<K, V1, S1>) -> bool` - Are the keys of self a subset of the keys of other?
- `fn new() -> Self` - Creates an empty `PtrWeakKeyHashMap.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `PtrWeakKeyHashMap with the given capacity.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `PtrWeakKeyHashMap with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `PtrWeakKeyHashMap with the given capacity and hasher.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: &'a <K as >::Strong) -> & mut <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Index**
  - `fn index(self: &Self, index: &'a <K as >::Strong) -> &<Self as >::Output`
- **From**
  - `fn from(value: [(<K as >::Strong, V); N]) -> Self` - Converts an array of key-value pairs into a map.
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &PtrWeakKeyHashMap<K, V1, S1>) -> bool`



## weak_table::PtrWeakWeakHashMap

*Struct*

A hash map with weak keys and weak values, hashed on key pointer.

When a weak pointer expires, its mapping is lazily removed.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty `PtrWeakWeakHashMap.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `PtrWeakWeakHashMap with the given capacity.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `PtrWeakWeakHashMap with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `PtrWeakWeakHashMap with the given capacity and hasher.
- `fn iter(self: &Self) -> Iter<ByPtr<K>, V>` - Gets an iterator over the keys and values.
- `fn keys(self: &Self) -> Keys<ByPtr<K>, V>` - Gets an iterator over the keys.
- `fn values(self: &Self) -> Values<ByPtr<K>, V>` - Gets an iterator over the values.
- `fn drain(self: & mut Self) -> Drain<ByPtr<K>, V>` - Gets a draining iterator, which removes all the values but retains the storage.
- `fn into_keys(self: Self) -> IntoKeys<ByPtr<K>, V>` - Returns an iterator that owns and consumes this map,
- `fn into_values(self: Self) -> IntoValues<ByPtr<K>, V>` - Returns an iterator that owns and consumes this map,
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, ByPtr<K>, V, F>` - Gets an iterator that removes and returns elements matching a given predicate.
- `fn remove_expired(self: & mut Self)` - Removes all mappings whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional mappings.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of mappings.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` mappings.
- `fn entry(self: & mut Self, key: <K as >::Strong) -> Entry<ByPtr<K>, V>` - Gets the requested entry.
- `fn get(self: &Self, key: &<K as >::Strong) -> Option<<V as >::Strong>` - Returns a reference to the value corresponding to the key.
- `fn contains_key(self: &Self, key: &<K as >::Strong) -> bool` - Returns true if the map contains the specified key.
- `fn insert(self: & mut Self, key: <K as >::Strong, value: <V as >::Strong) -> Option<<V as >::Strong>` - Unconditionally inserts the value, returning the old value if already present. Does not
- `fn remove(self: & mut Self, key: &<K as >::Strong) -> Option<<V as >::Strong>` - Removes the entry with the given key, if it exists, and returns the value.
- `fn retain<F>(self: & mut Self, f: F)` - Removes all mappings not satisfying the given predicate.
- `fn submap_with<F, S1, V1>(self: &Self, other: &PtrWeakWeakHashMap<K, V1, S1>, value_equal: F) -> bool` - Is this map a submap of the other, using the given value comparison.
- `fn is_submap<V1, S1>(self: &Self, other: &PtrWeakWeakHashMap<K, V1, S1>) -> bool` - Is self a submap of other?
- `fn domain_is_subset<V1, S1>(self: &Self, other: &PtrWeakWeakHashMap<K, V1, S1>) -> bool` - Are the keys of self a subset of the keys of other?
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the map empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the map.

**Traits:** Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **From**
  - `fn from(value: [(<K as >::Strong, <V as >::Strong); N]) -> Self` - Converts an array of key-value pairs into a map.
- **PartialEq**
  - `fn eq(self: &Self, other: &PtrWeakWeakHashMap<K, V1, S1>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## weak_table::TryReserveError

*Enum*

An error that can occur during a `try_reserve` method.

**Variants:**
- `CapacityOverflow` - The amount of memory that we would need to allocate
- `AllocError{ layout: core::alloc::Layout }` - We were unable to allocate memory to grow the table or set.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## weak_table::WeakHashSet

*Struct*

A hash set with weak elements, hashed on element value.

When a weak pointer expires, its mapping is lazily removed.

**Generic Parameters:**
- T
- S

**Tuple Struct**: `()`

**Methods:**

- `fn hasher(self: &Self) -> &S` - Returns a reference to the set's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the set can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the set empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the set.
- `fn remove_expired(self: & mut Self)` - Removes all elements whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional elements.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of elements.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` elements.
- `fn contains<Q>(self: &Self, key: &Q) -> bool` - Returns true if the set contains the specified key.
- `fn get<Q>(self: &Self, key: &Q) -> Option<<T as >::Strong>` - Gets a strong reference to the given key, if found.
- `fn insert(self: & mut Self, key: <T as >::Strong) -> bool` - Unconditionally inserts `key` into this set,
- `fn remove<Q>(self: & mut Self, key: &Q) -> bool` - Removes the entry matching the given key, if it exists.
- `fn take<Q>(self: & mut Self, key: &Q) -> Option<<T as >::Strong>` - Removes the entry matching the given key, if it exists, and return the it.
- `fn retain<F>(self: & mut Self, f: F)` - Removes all elements not satisfying the given predicate.
- `fn is_subset<S1>(self: &Self, other: &WeakHashSet<T, S1>) -> bool` - Is self a subset of other?
- `fn intersection<'a>(self: &'a Self, other: &'a WeakHashSet<T, S>) -> Intersection<'a, T, S>` - Returns an iterator that computes the intersection of this set
- `fn difference<'a>(self: &'a Self, other: &'a WeakHashSet<T, S>) -> Difference<'a, T, S>` - Returns an iterator that computes the difference of this set
- `fn union<'a>(self: &'a Self, other: &'a WeakHashSet<T, S>) -> Union<'a, T, S>` - Returns an iterator over that computes the union of this set and
- `fn symmetric_difference<'a>(self: &'a Self, other: &'a WeakHashSet<T, S>) -> SymmetricDifference<'a, T, S>` - Returns an iterator over that computes the symmetric difference of
- `fn is_superset(self: &Self, other: &WeakHashSet<T, S>) -> bool` - Returns true if every element of `other` is a also a member
- `fn is_disjoint(self: &Self, other: &WeakHashSet<T, S>) -> bool` - Returns true if this set has no members in common with `other`.
- `fn new() -> Self` - Creates an empty `WeakHashSet`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `WeakHashSet` with the given capacity.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `WeakHashSet` with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `WeakHashSet` with the given capacity and hasher.
- `fn iter(self: &Self) -> Iter<T>` - Gets an iterator over the elements of this set.
- `fn drain(self: & mut Self) -> Drain<T>` - Gets a draining iterator, which removes all the elements but retains the storage.
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, T, F>` - Gets an iterator that removes and returns elements matching a given predicate.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &WeakHashSet<T, S1>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **From**
  - `fn from(value: [<T as >::Strong; N]) -> Self` - Converts an array of elements into a set.



## weak_table::WeakKeyHashMap

*Struct*

A hash map with weak keys, hashed on key value.

When a weak pointer expires, its mapping is lazily removed.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `WeakKeyHashMap` with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `WeakKeyHashMap` with the given capacity and hasher.
- `fn iter(self: &Self) -> Iter<K, V>` - Gets an iterator over the keys and values.
- `fn keys(self: &Self) -> Keys<K, V>` - Gets an iterator over the keys.
- `fn values(self: &Self) -> Values<K, V>` - Gets an iterator over the values.
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - Gets an iterator over the keys and mutable values.
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - Gets an iterator over the mutable values.
- `fn drain(self: & mut Self) -> Drain<K, V>` - Gets a draining iterator, which removes all the values but retains the storage.
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Returns an iterator that owns and consumes this map,
- `fn into_values(self: Self) -> IntoValues<K, V>` - Returns an iterator that owns and consumes this map,
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, K, V, F>` - Gets an iterator that removes and returns elements matching a given predicate.
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the map empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the map.
- `fn remove_expired(self: & mut Self)` - Removes all mappings whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional mappings.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of mappings.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` mappings.
- `fn entry(self: & mut Self, key: <K as >::Strong) -> Entry<K, V>` - Gets the requested entry.
- `fn get<Q>(self: &Self, key: &Q) -> Option<&V>` - Returns a reference to the value corresponding to the key.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Returns true if the map contains the specified key.
- `fn get_key<Q>(self: &Self, key: &Q) -> Option<<K as >::Strong>` - Returns a strong reference to the key, if found.
- `fn get_both<Q>(self: &Self, key: &Q) -> Option<(<K as >::Strong, &V)>` - Returns a pair of a strong reference to the key, and a reference to the value, if present.
- `fn get_mut<Q>(self: & mut Self, key: &Q) -> Option<& mut V>` - Returns a mutable reference to the value corresponding to the key.
- `fn get_both_mut<Q>(self: & mut Self, key: &Q) -> Option<(<K as >::Strong, & mut V)>` - Returns a pair of a strong reference to the key, and a mutable reference to the value,
- `fn get_disjoint_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]` - Looks up mutable references to the values corresponding to several keys
- `fn get_both_disjoint_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(<K as >::Strong, & mut V)>; N]` - Looks up mutable references to the values corresponding to several keys
- `fn insert(self: & mut Self, key: <K as >::Strong, value: V) -> Option<V>` - Unconditionally inserts the value, returning the old value if already present.
- `fn remove<Q>(self: & mut Self, key: &Q) -> Option<V>` - Removes the entry with the given key, if it exists, and returns the value.
- `fn remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(<K as >::Strong, V)>` - Removes the entry with the given key, if it exists, and returns both the
- `fn retain<F>(self: & mut Self, f: F)` - Removes all mappings not satisfying the given predicate.
- `fn is_submap_with<F, S1, V1>(self: &Self, other: &WeakKeyHashMap<K, V1, S1>, cmp: F) -> bool` - Is this map a submap of the other under the given value comparison `cmp`?
- `fn is_submap<V1, S1>(self: &Self, other: &WeakKeyHashMap<K, V1, S1>) -> bool` - Is `self` a submap of `other`?
- `fn domain_is_subset<V1, S1>(self: &Self, other: &WeakKeyHashMap<K, V1, S1>) -> bool` - Are the keys of `self` a subset of the keys of `other`?
- `fn new() -> Self` - Creates an empty `WeakKeyHashMap`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `WeakKeyHashMap` with the given capacity.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: &'a Q) -> & mut <Self as >::Output`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **From**
  - `fn from(value: [(<K as >::Strong, V); N]) -> Self` - Converts an array of key-value pairs into a map.
- **Index**
  - `fn index(self: &Self, index: &'a Q) -> &<Self as >::Output`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &WeakKeyHashMap<K, V1, S1>) -> bool`



## weak_table::WeakValueHashMap

*Struct*

A hash map with weak values.

When a weak pointer expires, its mapping is lazily removed.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> Iter<K, V>` - Gets an iterator over the keys and values.
- `fn keys(self: &Self) -> Keys<K, V>` - Gets an iterator over the keys.
- `fn values(self: &Self) -> Values<K, V>` - Gets an iterator over the values.
- `fn drain(self: & mut Self) -> Drain<K, V>` - Gets a draining iterator, which removes all the values but retains the storage.
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Returns an iterator that owns and consumes this map,
- `fn into_values(self: Self) -> IntoValues<K, V>` - Returns an iterator that owns and consumes this map,
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, K, V, F>` - Gets an iterator that removes and returns elements matching a given predicate.
- `fn remove_expired(self: & mut Self)` - Removes all mappings whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional mappings.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of mappings.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` mappings.
- `fn entry(self: & mut Self, key: K) -> Entry<K, V>` - Gets the requested entry.
- `fn get<Q>(self: &Self, key: &Q) -> Option<<V as >::Strong>` - Returns a reference to the value corresponding to the key.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Returns true if the map contains the specified key.
- `fn insert(self: & mut Self, key: K, value: <V as >::Strong) -> Option<<V as >::Strong>` - Unconditionally inserts the value, returning the old value if already present.
- `fn remove<Q>(self: & mut Self, key: &Q) -> Option<<V as >::Strong>` - Removes the entry with the given key, if it exists, and returns the value.
- `fn remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(K, <V as >::Strong)>` - Removes the entry with the given key, if it exists, and returns both the
- `fn retain<F>(self: & mut Self, f: F)` - Removes all mappings not satisfying the given predicate.
- `fn is_submap_with<F, S1, V1>(self: &Self, other: &WeakValueHashMap<K, V1, S1>, value_equal: F) -> bool` - Is this map a submap of the other, using the given value comparison.
- `fn is_submap<V1, S1>(self: &Self, other: &WeakValueHashMap<K, V1, S1>) -> bool` - Is `self` a submap of `other`?
- `fn domain_is_subset<V1, S1>(self: &Self, other: &WeakValueHashMap<K, V1, S1>) -> bool` - Are the keys of `self` a subset of the keys of `other`?
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the map empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the map.
- `fn new() -> Self` - Creates an empty `WeakValueHashMap`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `WeakValueHashMap` with the given capacity.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `WeakValueHashMap` with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `WeakValueHashMap` with the given capacity and hasher.

**Traits:** Eq

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: [(K, <V as >::Strong); N]) -> Self` - Converts an array of key-value pairs into a map.
- **PartialEq**
  - `fn eq(self: &Self, other: &WeakValueHashMap<K, V1, S1>) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Default**
  - `fn default() -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`



## weak_table::WeakWeakHashMap

*Struct*

A hash map with weak keys and weak values, hashed on key value.

When a weak pointer expires, its mapping is lazily removed.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> Iter<K, V>` - Gets an iterator over the keys and values.
- `fn keys(self: &Self) -> Keys<K, V>` - Gets an iterator over the keys.
- `fn values(self: &Self) -> Values<K, V>` - Gets an iterator over the values.
- `fn drain(self: & mut Self) -> Drain<K, V>` - Gets a draining iterator, which removes all the values but retains the storage.
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Returns an iterator that owns and consumes this map,
- `fn into_values(self: Self) -> IntoValues<K, V>` - Returns an iterator that owns and consumes this map,
- `fn extract_if<'a, F>(self: &'a  mut Self, f: F) -> ExtractIf<'a, K, V, F>` - Gets an iterator that removes and returns elements matching a given predicate.
- `fn remove_expired(self: & mut Self)` - Removes all mappings whose keys have expired.
- `fn reserve(self: & mut Self, additional_capacity: usize)` - Reserves room for additional elements.
- `fn try_reserve(self: & mut Self, additional_capacity: usize) -> Result<(), crate::TryReserveError>` - Tries to reserve room for additional mappings.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity to the minimum to hold the current number of mappings.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity to hold no fewer than `min_capacity` mappings.
- `fn entry(self: & mut Self, key: <K as >::Strong) -> Entry<K, V>` - Gets the requested entry.
- `fn get<Q>(self: &Self, key: &Q) -> Option<<V as >::Strong>` - Returns a reference to the value corresponding to the key.
- `fn get_key<Q>(self: &Self, key: &Q) -> Option<<K as >::Strong>` - Returns the strong reference to the key, if present.
- `fn get_both<Q>(self: &Self, key: &Q) -> Option<(<K as >::Strong, <V as >::Strong)>` - Returns strong references to both the key and the value, if present.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Returns true if the map contains the specified key.
- `fn insert(self: & mut Self, key: <K as >::Strong, value: <V as >::Strong) -> Option<<V as >::Strong>` - Unconditionally inserts the value, returning the old value if already present.
- `fn remove<Q>(self: & mut Self, key: &Q) -> Option<<V as >::Strong>` - Removes the entry with the given key, if it exists, and returns the value.
- `fn remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(<K as >::Strong, <V as >::Strong)>` - Removes the entry with the given key, if it exists, and returns both the
- `fn retain<F>(self: & mut Self, f: F)` - Removes all mappings not satisfying the given predicate.
- `fn is_submap_with<F, S1, V1>(self: &Self, other: &WeakWeakHashMap<K, V1, S1>, value_equal: F) -> bool` - Is this map a submap of the other, using the given value comparison.
- `fn is_submap<V1, S1>(self: &Self, other: &WeakWeakHashMap<K, V1, S1>) -> bool` - Is `self` a submap of `other`?
- `fn domain_is_subset<V1, S1>(self: &Self, other: &WeakWeakHashMap<K, V1, S1>) -> bool` - Are the keys of `self` a subset of the keys of `other`?
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's `BuildHasher`.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns an over-approximation of the number of elements.
- `fn is_empty(self: &Self) -> bool` - Is the map empty?
- `fn load_factor(self: &Self) -> f32` - Returns proportion of buckets that are used.
- `fn clear(self: & mut Self)` - Remove all elements from the map.
- `fn new() -> Self` - Creates an empty `WeakWeakHashMap.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `WeakWeakHashMap with the given capacity.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `WeakWeakHashMap with the given hasher.
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `WeakWeakHashMap with the given capacity and hasher.

**Traits:** Eq

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter` - Creates an owning iterator from `self`.
- **From**
  - `fn from(value: [(<K as >::Strong, <V as >::Strong); N]) -> Self` - Converts an array of key-value pairs into a map.
- **PartialEq**
  - `fn eq(self: &Self, other: &WeakWeakHashMap<K, V1, S1>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## Module: ptr_weak_hash_set

A hash set where the elements are held by weak pointers and compared by pointer.



## Module: ptr_weak_key_hash_map

A hash map where the keys are held by weak pointers and compared by pointer.



## Module: ptr_weak_weak_hash_map

A hash map where the keys and values are both held by weak pointers, and keys are compared by
pointer.



## Module: traits

Traits for describing strong and weak pointers and their use as elements and keys.

These traits provide mechanisms for converting between weak and strong pointers
([`WeakElement`](trait.WeakElement.html)) and for dereferencing strong pointers
([`WeakKey`](trait.WeakKey.html)). Implementations of these traits are provided for
`std::rc::Weak` and `std::sync::Weak`. If you would like to use your own pointer type
as a weak element, you need to implement `WeakElement` for your weak pointer type; to use it
as a weak key, implement `WeakKey` as well.



## Module: weak_hash_set

A hash set where the elements are held by weak pointers and compared by value.



## Module: weak_key_hash_map

A hash map where the keys are held by weak pointers and compared by key value.



## Module: weak_value_hash_map

A hash map where the values are held by weak pointers.



## Module: weak_weak_hash_map

A hash map where the keys and values are both held by weak pointers, and keys are compared by
value.



