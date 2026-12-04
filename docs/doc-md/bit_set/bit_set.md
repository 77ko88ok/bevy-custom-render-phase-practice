**bit_set**

# Module: bit_set

## Contents

**Structs**

- [`BitSet`](#bitset)
- [`Difference`](#difference)
- [`Intersection`](#intersection)
- [`Iter`](#iter) - An iterator for `BitSet`.
- [`SymmetricDifference`](#symmetricdifference)
- [`Union`](#union)

---

## bit_set::BitSet

*Struct*

**Generic Parameters:**
- B

**Methods:**

- `fn new_general() -> Self` - Creates a new empty `BitSet`.
- `fn with_capacity_general(nbits: usize) -> Self` - Creates a new `BitSet` with initially no contents, able to
- `fn from_bit_vec_general(bit_vec: BitVec<B>) -> Self` - Creates a new `BitSet` from the given bit vector.
- `fn from_bytes_general(bytes: &[u8]) -> Self`
- `fn capacity(self: &Self) -> usize` - Returns the capacity in bits for this bit vector. Inserting any
- `fn reserve_len(self: & mut Self, len: usize)` - Reserves capacity for the given `BitSet` to contain `len` distinct elements. In the case
- `fn reserve_len_exact(self: & mut Self, len: usize)` - Reserves the minimum capacity for the given `BitSet` to contain `len` distinct elements.
- `fn into_bit_vec(self: Self) -> BitVec<B>` - Consumes this set to return the underlying bit vector.
- `fn get_ref(self: &Self) -> &BitVec<B>` - Returns a reference to the underlying bit vector.
- `fn get_mut(self: & mut Self) -> & mut BitVec<B>` - Returns a mutable reference to the underlying bit vector.
- `fn shrink_to_fit(self: & mut Self)` - Truncates the underlying vector to the least length required.
- `fn iter(self: &Self) -> Iter<B>` - Iterator over each usize stored in the `BitSet`.
- `fn union<'a>(self: &'a Self, other: &'a Self) -> Union<'a, B>` - Iterator over each usize stored in `self` union `other`.
- `fn intersection<'a>(self: &'a Self, other: &'a Self) -> Intersection<'a, B>` - Iterator over each usize stored in `self` intersect `other`.
- `fn difference<'a>(self: &'a Self, other: &'a Self) -> Difference<'a, B>` - Iterator over each usize stored in the `self` setminus `other`.
- `fn symmetric_difference<'a>(self: &'a Self, other: &'a Self) -> SymmetricDifference<'a, B>` - Iterator over each usize stored in the symmetric difference of `self` and `other`.
- `fn union_with(self: & mut Self, other: &Self)` - Unions in-place with the specified other bit vector.
- `fn intersect_with(self: & mut Self, other: &Self)` - Intersects in-place with the specified other bit vector.
- `fn difference_with(self: & mut Self, other: &Self)` - Makes this bit vector the difference with the specified other bit vector
- `fn symmetric_difference_with(self: & mut Self, other: &Self)` - Makes this bit vector the symmetric difference with the specified other
- `fn count(self: &Self) -> usize` - Counts the number of set bits in this set.
- `fn len(self: &Self) -> usize` - Counts the number of set bits in this set.
- `fn is_empty(self: &Self) -> bool` - Returns whether there are no bits set in this set
- `fn make_empty(self: & mut Self)` - Removes all elements of this set.
- `fn reset(self: & mut Self)` - Resets this set to an empty state.
- `fn clear(self: & mut Self)` - Clears all bits in this set
- `fn contains(self: &Self, value: usize) -> bool` - Returns `true` if this set contains the specified integer.
- `fn is_disjoint(self: &Self, other: &Self) -> bool` - Returns `true` if the set has no elements in common with `other`.
- `fn is_subset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a subset of another.
- `fn is_superset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a superset of another.
- `fn insert(self: & mut Self, value: usize) -> bool` - Adds a value to the set. Returns `true` if the value was not already
- `fn remove(self: & mut Self, value: usize) -> bool` - Removes a value from the set. Returns `true` if the value was
- `fn truncate(self: & mut Self, element: usize)` - Excludes `element` and all greater elements from the `BitSet`.
- `fn new() -> Self` - Creates a new empty `BitSet`.
- `fn with_capacity(nbits: usize) -> Self` - Creates a new `BitSet` with initially no contents, able to
- `fn from_bit_vec(bit_vec: BitVec) -> Self` - Creates a new `BitSet` from the given bit vector.
- `fn from_bytes(bytes: &[u8]) -> Self`

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, other: &Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`



## bit_set::Difference

*Struct*

**Generic Parameters:**
- 'a
- B

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bit_set::Intersection

*Struct*

**Generic Parameters:**
- 'a
- B

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bit_set::Iter

*Struct*

An iterator for `BitSet`.

**Generic Parameters:**
- 'a
- B

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`



## bit_set::SymmetricDifference

*Struct*

**Generic Parameters:**
- 'a
- B

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bit_set::Union

*Struct*

**Generic Parameters:**
- 'a
- B

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



