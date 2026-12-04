**indexmap > set > slice**

# Module: set::slice

## Contents

**Structs**

- [`Slice`](#slice) - A dynamically-sized slice of values in an [`IndexSet`].

---

## indexmap::set::slice::Slice

*Struct*

A dynamically-sized slice of values in an [`IndexSet`].

This supports indexed operations much like a `[T]` slice,
but not any hashed operations on the values.

Unlike `IndexSet`, `Slice` does consider the order for [`PartialEq`]
and [`Eq`], and it also implements [`PartialOrd`], [`Ord`], and [`Hash`].

**Generic Parameters:**
- T

**Methods:**

- `fn new<'a>() -> &'a Self` - Returns an empty slice.
- `fn len(self: &Self) -> usize` - Return the number of elements in the set slice.
- `fn is_empty(self: &Self) -> bool` - Returns true if the set slice contains no elements.
- `fn get_index(self: &Self, index: usize) -> Option<&T>` - Get a value by index.
- `fn get_range<R>(self: &Self, range: R) -> Option<&Self>` - Returns a slice of values in the given range of indices.
- `fn first(self: &Self) -> Option<&T>` - Get the first value.
- `fn last(self: &Self) -> Option<&T>` - Get the last value.
- `fn split_at(self: &Self, index: usize) -> (&Self, &Self)` - Divides one slice into two at an index.
- `fn split_at_checked(self: &Self, index: usize) -> Option<(&Self, &Self)>` - Divides one slice into two at an index.
- `fn split_first(self: &Self) -> Option<(&T, &Self)>` - Returns the first value and the rest of the slice,
- `fn split_last(self: &Self) -> Option<(&T, &Self)>` - Returns the last value and the rest of the slice,
- `fn iter(self: &Self) -> Iter<T>` - Return an iterator over the values of the set slice.
- `fn binary_search(self: &Self, x: &T) -> Result<usize, usize>` - Search over a sorted set for a value.
- `fn binary_search_by<'a, F>(self: &'a Self, f: F) -> Result<usize, usize>` - Search over a sorted set with a comparator function.
- `fn binary_search_by_key<'a, B, F>(self: &'a Self, b: &B, f: F) -> Result<usize, usize>` - Search over a sorted set with an extraction function.
- `fn is_sorted(self: &Self) -> bool` - Checks if the values of this slice are sorted.
- `fn is_sorted_by<'a, F>(self: &'a Self, cmp: F) -> bool` - Checks if this slice is sorted using the given comparator function.
- `fn is_sorted_by_key<'a, F, K>(self: &'a Self, sort_key: F) -> bool` - Checks if this slice is sorted using the given sort-key function.
- `fn partition_point<P>(self: &Self, pred: P) -> usize` - Returns the index of the partition point of a sorted set according to the given predicate

**Traits:** Eq

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, range: ops::RangeFull) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Slice<U>) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Index**
  - `fn index(self: &Self, range: ops::RangeInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, range: ops::RangeTo<usize>) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &[U; N]) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, range: ops::RangeToInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, range: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Serialize**
  - `fn serialize<Se>(self: &Self, serializer: Se) -> Result<<Se as >::Ok, <Se as >::Error>`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &[U]) -> bool`
- **Index**
  - `fn index(self: &Self, range: ops::Range<usize>) -> &<Self as >::Output`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Index**
  - `fn index(self: &Self, range: ops::RangeFrom<usize>) -> &<Self as >::Output`



