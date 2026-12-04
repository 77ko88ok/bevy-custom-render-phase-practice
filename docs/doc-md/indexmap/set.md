**indexmap > set**

# Module: set

## Contents

**Structs**

- [`IndexSet`](#indexset) - A hash set where the iteration order of the values is independent of their

---

## indexmap::set::IndexSet

*Struct*

A hash set where the iteration order of the values is independent of their
hash values.

The interface is closely compatible with the standard
[`HashSet`][std::collections::HashSet],
but also has additional features.

# Order

The values have a consistent order that is determined by the sequence of
insertion and removal calls on the set. The order does not depend on the
values or the hash function at all. Note that insertion order and value
are not affected if a re-insertion is attempted once an element is
already present.

All iterators traverse the set *in order*.  Set operation iterators like
[`IndexSet::union`] produce a concatenated order, as do their matching "bitwise"
operators.  See their documentation for specifics.

The insertion order is preserved, with **notable exceptions** like the
[`.remove()`][Self::remove] or [`.swap_remove()`][Self::swap_remove] methods.
Methods such as [`.sort_by()`][Self::sort_by] of
course result in a new order, depending on the sorting order.

# Indices

The values are indexed in a compact range without holes in the range
`0..self.len()`. For example, the method `.get_full` looks up the index for
a value, and the method `.get_index` looks up the value by index.

# Complexity

Internally, `IndexSet<T, S>` just holds an [`IndexMap<T, (), S>`](IndexMap). Thus the complexity
of the two are the same for most methods.

# Examples

```
use indexmap::IndexSet;

// Collects which letters appear in a sentence.
let letters: IndexSet<_> = "a short treatise on fungi".chars().collect();

assert!(letters.contains(&'s'));
assert!(letters.contains(&'t'));
assert!(letters.contains(&'u'));
assert!(!letters.contains(&'y'));
```

**Generic Parameters:**
- T
- S

**Methods:**

- `fn with_capacity_and_hasher(n: usize, hash_builder: S) -> Self` - Create a new set with capacity for `n` elements.
- `fn with_hasher(hash_builder: S) -> Self` - Create a new set with `hash_builder`.
- `fn capacity(self: &Self) -> usize` - Return the number of elements the set can hold without reallocating.
- `fn hasher(self: &Self) -> &S` - Return a reference to the set's `BuildHasher`.
- `fn len(self: &Self) -> usize` - Return the number of elements in the set.
- `fn is_empty(self: &Self) -> bool` - Returns true if the set contains no elements.
- `fn iter(self: &Self) -> Iter<T>` - Return an iterator over the values of the set, in their order
- `fn clear(self: & mut Self)` - Remove all elements in the set, while preserving its capacity.
- `fn truncate(self: & mut Self, len: usize)` - Shortens the set, keeping the first `len` elements and dropping the rest.
- `fn drain<R>(self: & mut Self, range: R) -> Drain<T>` - Clears the `IndexSet` in the given index range, returning those values
- `fn extract_if<F, R>(self: & mut Self, range: R, pred: F) -> ExtractIf<T, F>` - Creates an iterator which uses a closure to determine if a value should be removed,
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the collection into two at the given index.
- `fn reserve(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more values.
- `fn reserve_exact(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more values, without over-allocating.
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Try to reserve capacity for `additional` more values.
- `fn try_reserve_exact(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Try to reserve capacity for `additional` more values, without over-allocating.
- `fn shrink_to_fit(self: & mut Self)` - Shrink the capacity of the set as much as possible.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrink the capacity of the set with a lower limit.
- `fn pop(self: & mut Self) -> Option<T>` - Remove the last value
- `fn pop_if<impl FnOnce(&T) -> bool>(self: & mut Self, predicate: impl Trait) -> Option<T>` - Removes and returns the last value from a set if the predicate
- `fn retain<F>(self: & mut Self, keep: F)` - Scan through each value in the set and keep those where the
- `fn sort(self: & mut Self)` - Sort the set's values by their default ordering.
- `fn sort_by<F>(self: & mut Self, cmp: F)` - Sort the set's values in place using the comparison function `cmp`.
- `fn sorted_by<F>(self: Self, cmp: F) -> IntoIter<T>` - Sort the values of the set and return a by-value iterator of
- `fn sort_by_key<K, F>(self: & mut Self, sort_key: F)` - Sort the set's values in place using a key extraction function.
- `fn sort_unstable(self: & mut Self)` - Sort the set's values by their default ordering.
- `fn sort_unstable_by<F>(self: & mut Self, cmp: F)` - Sort the set's values in place using the comparison function `cmp`.
- `fn sorted_unstable_by<F>(self: Self, cmp: F) -> IntoIter<T>` - Sort the values of the set and return a by-value iterator of
- `fn sort_unstable_by_key<K, F>(self: & mut Self, sort_key: F)` - Sort the set's values in place using a key extraction function.
- `fn sort_by_cached_key<K, F>(self: & mut Self, sort_key: F)` - Sort the set's values in place using a key extraction function.
- `fn binary_search(self: &Self, x: &T) -> Result<usize, usize>` - Search over a sorted set for a value.
- `fn binary_search_by<'a, F>(self: &'a Self, f: F) -> Result<usize, usize>` - Search over a sorted set with a comparator function.
- `fn binary_search_by_key<'a, B, F>(self: &'a Self, b: &B, f: F) -> Result<usize, usize>` - Search over a sorted set with an extraction function.
- `fn is_sorted(self: &Self) -> bool` - Checks if the values of this set are sorted.
- `fn is_sorted_by<'a, F>(self: &'a Self, cmp: F) -> bool` - Checks if this set is sorted using the given comparator function.
- `fn is_sorted_by_key<'a, F, K>(self: &'a Self, sort_key: F) -> bool` - Checks if this set is sorted using the given sort-key function.
- `fn partition_point<P>(self: &Self, pred: P) -> usize` - Returns the index of the partition point of a sorted set according to the given predicate
- `fn reverse(self: & mut Self)` - Reverses the order of the set's values in place.
- `fn as_slice(self: &Self) -> &Slice<T>` - Returns a slice of all the values in the set.
- `fn into_boxed_slice(self: Self) -> Box<Slice<T>>` - Converts into a boxed slice of all the values in the set.
- `fn get_index(self: &Self, index: usize) -> Option<&T>` - Get a value by index
- `fn get_range<R>(self: &Self, range: R) -> Option<&Slice<T>>` - Returns a slice of values in the given range of indices.
- `fn first(self: &Self) -> Option<&T>` - Get the first value
- `fn last(self: &Self) -> Option<&T>` - Get the last value
- `fn swap_remove_index(self: & mut Self, index: usize) -> Option<T>` - Remove the value by index
- `fn shift_remove_index(self: & mut Self, index: usize) -> Option<T>` - Remove the value by index
- `fn move_index(self: & mut Self, from: usize, to: usize)` - Moves the position of a value from one index to another
- `fn swap_indices(self: & mut Self, a: usize, b: usize)` - Swaps the position of two values in the set.
- `fn contains<Q>(self: &Self, value: &Q) -> bool` - Return `true` if an equivalent to `value` exists in the set.
- `fn get<Q>(self: &Self, value: &Q) -> Option<&T>` - Return a reference to the value stored in the set, if it is present,
- `fn get_full<Q>(self: &Self, value: &Q) -> Option<(usize, &T)>` - Return item index and value
- `fn get_index_of<Q>(self: &Self, value: &Q) -> Option<usize>` - Return item index, if it exists in the set
- `fn remove<Q>(self: & mut Self, value: &Q) -> bool` - Remove the value from the set, and return `true` if it was present.
- `fn swap_remove<Q>(self: & mut Self, value: &Q) -> bool` - Remove the value from the set, and return `true` if it was present.
- `fn shift_remove<Q>(self: & mut Self, value: &Q) -> bool` - Remove the value from the set, and return `true` if it was present.
- `fn take<Q>(self: & mut Self, value: &Q) -> Option<T>` - Removes and returns the value in the set, if any, that is equal to the
- `fn swap_take<Q>(self: & mut Self, value: &Q) -> Option<T>` - Removes and returns the value in the set, if any, that is equal to the
- `fn shift_take<Q>(self: & mut Self, value: &Q) -> Option<T>` - Removes and returns the value in the set, if any, that is equal to the
- `fn swap_remove_full<Q>(self: & mut Self, value: &Q) -> Option<(usize, T)>` - Remove the value from the set return it and the index it had.
- `fn shift_remove_full<Q>(self: & mut Self, value: &Q) -> Option<(usize, T)>` - Remove the value from the set return it and the index it had.
- `fn insert(self: & mut Self, value: T) -> bool` - Insert the value into the set.
- `fn insert_full(self: & mut Self, value: T) -> (usize, bool)` - Insert the value into the set, and get its index.
- `fn insert_sorted(self: & mut Self, value: T) -> (usize, bool)` - Insert the value into the set at its ordered position among sorted values.
- `fn insert_sorted_by<F>(self: & mut Self, value: T, cmp: F) -> (usize, bool)` - Insert the value into the set at its ordered position among values
- `fn insert_sorted_by_key<B, F>(self: & mut Self, value: T, sort_key: F) -> (usize, bool)` - Insert the value into the set at its ordered position among values
- `fn insert_before(self: & mut Self, index: usize, value: T) -> (usize, bool)` - Insert the value into the set before the value at the given index, or at the end.
- `fn shift_insert(self: & mut Self, index: usize, value: T) -> bool` - Insert the value into the set at the given index.
- `fn replace(self: & mut Self, value: T) -> Option<T>` - Adds a value to the set, replacing the existing value, if any, that is
- `fn replace_full(self: & mut Self, value: T) -> (usize, Option<T>)` - Adds a value to the set, replacing the existing value, if any, that is
- `fn replace_index(self: & mut Self, index: usize, value: T) -> Result<T, (usize, T)>` - Replaces the value at the given index. The new value does not need to be
- `fn difference<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> Difference<'a, T, S2>` - Return an iterator over the values that are in `self` but not `other`.
- `fn symmetric_difference<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> SymmetricDifference<'a, T, S, S2>` - Return an iterator over the values that are in `self` or `other`,
- `fn intersection<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> Intersection<'a, T, S2>` - Return an iterator over the values that are in both `self` and `other`.
- `fn union<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> Union<'a, T, S>` - Return an iterator over all values that are in `self` or `other`.
- `fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as >::IntoIter, T, S>` - Creates a splicing iterator that replaces the specified range in the set
- `fn append<S2>(self: & mut Self, other: & mut IndexSet<T, S2>)` - Moves all values from `other` into `self`, leaving `other` empty.
- `fn new() -> Self` - Create a new set. (Does not allocate.)
- `fn with_capacity(n: usize) -> Self` - Create a new set with capacity for `n` elements.
- `fn is_disjoint<S2>(self: &Self, other: &IndexSet<T, S2>) -> bool` - Returns `true` if `self` has no elements in common with `other`.
- `fn is_subset<S2>(self: &Self, other: &IndexSet<T, S2>) -> bool` - Returns `true` if all elements of `self` are contained in `other`.
- `fn is_superset<S2>(self: &Self, other: &IndexSet<T, S2>) -> bool` - Returns `true` if all elements of `other` are contained in `self`.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, other: &Self)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Default**
  - `fn default() -> Self` - Return an empty [`IndexSet`]
- **Index**
  - `fn index(self: &Self, range: ops::Range<usize>) -> &<Self as >::Output`
- **Serialize**
  - `fn serialize<Se>(self: &Self, serializer: Se) -> Result<<Se as >::Ok, <Se as >::Error>`
- **From**
  - `fn from(arr: [T; N]) -> Self` - # Examples
- **Index**
  - `fn index(self: &Self, range: ops::RangeFrom<usize>) -> &<Self as >::Output`
- **MutableValues**
  - `fn get_full_mut2<Q>(self: & mut Self, value: &Q) -> Option<(usize, & mut T)>`
  - `fn get_index_mut2(self: & mut Self, index: usize) -> Option<& mut T>`
  - `fn retain2<F>(self: & mut Self, keep: F)`
- **Extend**
  - `fn extend<I>(self: & mut Self, iterable: I)`
- **Index**
  - `fn index(self: &Self, range: ops::RangeFull) -> &<Self as >::Output`
- **IntoDeserializer**
  - `fn into_deserializer(self: Self) -> <Self as >::Deserializer`
- **Index**
  - `fn index(self: &Self, range: ops::RangeInclusive<usize>) -> &<Self as >::Output`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self`
- **Index**
  - `fn index(self: &Self, range: ops::RangeTo<usize>) -> &<Self as >::Output`
- **Extend**
  - `fn extend<I>(self: & mut Self, iterable: I)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, range: ops::RangeToInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: usize) -> &T` - Returns a reference to the value at the supplied `index`.
- **Index**
  - `fn index(self: &Self, range: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &IndexSet<T, S2>) -> bool`



