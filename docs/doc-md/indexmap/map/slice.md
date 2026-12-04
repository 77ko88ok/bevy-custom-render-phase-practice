**indexmap > map > slice**

# Module: map::slice

## Contents

**Structs**

- [`Slice`](#slice) - A dynamically-sized slice of key-value pairs in an [`IndexMap`].

---

## indexmap::map::slice::Slice

*Struct*

A dynamically-sized slice of key-value pairs in an [`IndexMap`].

This supports indexed operations much like a `[(K, V)]` slice,
but not any hashed operations on the map keys.

Unlike `IndexMap`, `Slice` does consider the order for [`PartialEq`]
and [`Eq`], and it also implements [`PartialOrd`], [`Ord`], and [`Hash`].

**Generic Parameters:**
- K
- V

**Methods:**

- `fn new<'a>() -> &'a Self` - Returns an empty slice.
- `fn new_mut<'a>() -> &'a  mut Self` - Returns an empty mutable slice.
- `fn len(self: &Self) -> usize` - Return the number of key-value pairs in the map slice.
- `fn is_empty(self: &Self) -> bool` - Returns true if the map slice contains no elements.
- `fn get_index(self: &Self, index: usize) -> Option<(&K, &V)>` - Get a key-value pair by index.
- `fn get_index_mut(self: & mut Self, index: usize) -> Option<(&K, & mut V)>` - Get a key-value pair by index, with mutable access to the value.
- `fn get_range<R>(self: &Self, range: R) -> Option<&Self>` - Returns a slice of key-value pairs in the given range of indices.
- `fn get_range_mut<R>(self: & mut Self, range: R) -> Option<& mut Self>` - Returns a mutable slice of key-value pairs in the given range of indices.
- `fn first(self: &Self) -> Option<(&K, &V)>` - Get the first key-value pair.
- `fn first_mut(self: & mut Self) -> Option<(&K, & mut V)>` - Get the first key-value pair, with mutable access to the value.
- `fn last(self: &Self) -> Option<(&K, &V)>` - Get the last key-value pair.
- `fn last_mut(self: & mut Self) -> Option<(&K, & mut V)>` - Get the last key-value pair, with mutable access to the value.
- `fn split_at(self: &Self, index: usize) -> (&Self, &Self)` - Divides one slice into two at an index.
- `fn split_at_mut(self: & mut Self, index: usize) -> (& mut Self, & mut Self)` - Divides one mutable slice into two at an index.
- `fn split_at_checked(self: &Self, index: usize) -> Option<(&Self, &Self)>` - Divides one slice into two at an index.
- `fn split_at_mut_checked(self: & mut Self, index: usize) -> Option<(& mut Self, & mut Self)>` - Divides one mutable slice into two at an index.
- `fn split_first(self: &Self) -> Option<((&K, &V), &Self)>` - Returns the first key-value pair and the rest of the slice,
- `fn split_first_mut(self: & mut Self) -> Option<((&K, & mut V), & mut Self)>` - Returns the first key-value pair and the rest of the slice,
- `fn split_last(self: &Self) -> Option<((&K, &V), &Self)>` - Returns the last key-value pair and the rest of the slice,
- `fn split_last_mut(self: & mut Self) -> Option<((&K, & mut V), & mut Self)>` - Returns the last key-value pair and the rest of the slice,
- `fn iter(self: &Self) -> Iter<K, V>` - Return an iterator over the key-value pairs of the map slice.
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - Return an iterator over the key-value pairs of the map slice.
- `fn keys(self: &Self) -> Keys<K, V>` - Return an iterator over the keys of the map slice.
- `fn into_keys(self: Box<Self>) -> IntoKeys<K, V>` - Return an owning iterator over the keys of the map slice.
- `fn values(self: &Self) -> Values<K, V>` - Return an iterator over the values of the map slice.
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - Return an iterator over mutable references to the values of the map slice.
- `fn into_values(self: Box<Self>) -> IntoValues<K, V>` - Return an owning iterator over the values of the map slice.
- `fn binary_search_keys(self: &Self, x: &K) -> Result<usize, usize>` - Search over a sorted map for a key.
- `fn binary_search_by<'a, F>(self: &'a Self, f: F) -> Result<usize, usize>` - Search over a sorted map with a comparator function.
- `fn binary_search_by_key<'a, B, F>(self: &'a Self, b: &B, f: F) -> Result<usize, usize>` - Search over a sorted map with an extraction function.
- `fn is_sorted(self: &Self) -> bool` - Checks if the keys of this slice are sorted.
- `fn is_sorted_by<'a, F>(self: &'a Self, cmp: F) -> bool` - Checks if this slice is sorted using the given comparator function.
- `fn is_sorted_by_key<'a, F, T>(self: &'a Self, sort_key: F) -> bool` - Checks if this slice is sorted using the given sort-key function.
- `fn partition_point<P>(self: &Self, pred: P) -> usize` - Returns the index of the partition point of a sorted map according to the given predicate
- `fn get_disjoint_mut<const N>(self: & mut Self, indices: [usize; N]) -> Result<[(&K, & mut V); N], GetDisjointMutError>` - Get an array of `N` key-value pairs by `N` indices

**Traits:** Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<T>(self: &Self, serializer: T) -> Result<<T as >::Ok, <T as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &[(K2, V2); N]) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeTo<usize>) -> & mut Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, range: ops::RangeInclusive<usize>) -> &Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::Range<usize>) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeToInclusive<usize>) -> & mut Self`
- **Index**
  - `fn index(self: &Self, range: ops::RangeTo<usize>) -> &Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeFrom<usize>) -> & mut Self`
- **Index**
  - `fn index(self: &Self, range: ops::Range<usize>) -> &Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: (Bound<usize>, Bound<usize>)) -> & mut Self`
- **Index**
  - `fn index(self: &Self, range: ops::RangeToInclusive<usize>) -> &Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &[(K2, V2)]) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut V`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeFull) -> & mut Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Index**
  - `fn index(self: &Self, range: ops::RangeFrom<usize>) -> &Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Index**
  - `fn index(self: &Self, range: (Bound<usize>, Bound<usize>)) -> &Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Slice<K2, V2>) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, range: ops::RangeInclusive<usize>) -> & mut Self`
- **Index**
  - `fn index(self: &Self, index: usize) -> &V`
- **Index**
  - `fn index(self: &Self, range: ops::RangeFull) -> &Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



