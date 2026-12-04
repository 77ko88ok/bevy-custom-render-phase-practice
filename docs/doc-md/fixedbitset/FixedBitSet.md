**fixedbitset**

# Module: fixedbitset

## Contents

**Structs**

- [`Difference`](#difference) - An iterator producing elements in the difference of two sets.
- [`FixedBitSet`](#fixedbitset) - `FixedBitSet` is a simple fixed size set of bits that each can
- [`Intersection`](#intersection) - An iterator producing elements in the intersection of two sets.
- [`IntoOnes`](#intoones)
- [`Ones`](#ones) - An  iterator producing the indices of the set bit in a set.
- [`SymmetricDifference`](#symmetricdifference) - An iterator producing elements in the symmetric difference of two sets.
- [`Union`](#union) - An iterator producing elements in the union of two sets.
- [`Zeroes`](#zeroes) - An  iterator producing the indices of the unset bit in a set.

**Type Aliases**

- [`Block`](#block)

---

## fixedbitset::Block

*Type Alias*: `usize`



## fixedbitset::Difference

*Struct*

An iterator producing elements in the difference of two sets.

This struct is created by the [`FixedBitSet::difference`] method.

**Generic Parameters:**
- 'a

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## fixedbitset::FixedBitSet

*Struct*

`FixedBitSet` is a simple fixed size set of bits that each can
be enabled (1 / **true**) or disabled (0 / **false**).

The bit set has a fixed capacity in terms of enabling bits (and the
capacity can grow using the `grow` method).

Derived traits depend on both the zeros and ones, so [0,1] is not equal to
[0,1,0].

**Methods:**

- `fn new() -> Self` - Create a new empty **FixedBitSet**.
- `fn with_capacity(bits: usize) -> Self` - Create a new **FixedBitSet** with a specific number of bits,
- `fn with_capacity_and_blocks<I>(bits: usize, blocks: I) -> Self` - Create a new **FixedBitSet** with a specific number of bits,
- `fn grow(self: & mut Self, bits: usize)` - Grow capacity to **bits**, all new bits initialized to zero
- `fn grow_and_insert(self: & mut Self, bits: usize)` - Grows the internal size of the bitset before inserting a bit
- `fn len(self: &Self) -> usize` - The length of the [`FixedBitSet`] in bits.
- `fn is_empty(self: &Self) -> bool` - `true` if the [`FixedBitSet`] is empty.
- `fn is_clear(self: &Self) -> bool` - `true` if all bits in the [`FixedBitSet`] are unset.
- `fn minimum(self: &Self) -> Option<usize>` - Finds the lowest set bit in the bitset.
- `fn maximum(self: &Self) -> Option<usize>` - Finds the highest set bit in the bitset.
- `fn is_full(self: &Self) -> bool` - `true` if all bits in the [`FixedBitSet`] are set.
- `fn contains(self: &Self, bit: usize) -> bool` - Return **true** if the bit is enabled in the **FixedBitSet**,
- `fn contains_unchecked(self: &Self, bit: usize) -> bool` - Return **true** if the bit is enabled in the **FixedBitSet**,
- `fn clear(self: & mut Self)` - Clear all bits.
- `fn insert(self: & mut Self, bit: usize)` - Enable `bit`.
- `fn insert_unchecked(self: & mut Self, bit: usize)` - Enable `bit` without any length checks.
- `fn remove(self: & mut Self, bit: usize)` - Disable `bit`.
- `fn remove_unchecked(self: & mut Self, bit: usize)` - Disable `bit` without any bounds checking.
- `fn put(self: & mut Self, bit: usize) -> bool` - Enable `bit`, and return its previous value.
- `fn put_unchecked(self: & mut Self, bit: usize) -> bool` - Enable `bit`, and return its previous value without doing any bounds checking.
- `fn toggle(self: & mut Self, bit: usize)` - Toggle `bit` (inverting its state).
- `fn toggle_unchecked(self: & mut Self, bit: usize)` - Toggle `bit` (inverting its state) without any bounds checking.
- `fn set(self: & mut Self, bit: usize, enabled: bool)` - Sets a bit to the provided `enabled` value.
- `fn set_unchecked(self: & mut Self, bit: usize, enabled: bool)` - Sets a bit to the provided `enabled` value without doing any bounds checking.
- `fn copy_bit(self: & mut Self, from: usize, to: usize)` - Copies boolean value from specified bit to the specified bit.
- `fn copy_bit_unchecked(self: & mut Self, from: usize, to: usize)` - Copies boolean value from specified bit to the specified bit.
- `fn count_ones<T>(self: &Self, range: T) -> usize` - Count the number of set bits in the given bit range.
- `fn count_zeroes<T>(self: &Self, range: T) -> usize` - Count the number of unset bits in the given bit range.
- `fn set_range<T>(self: & mut Self, range: T, enabled: bool)` - Sets every bit in the given range to the given state (`enabled`)
- `fn insert_range<T>(self: & mut Self, range: T)` - Enables every bit in the given range.
- `fn remove_range<T>(self: & mut Self, range: T)` - Disables every bit in the given range.
- `fn toggle_range<T>(self: & mut Self, range: T)` - Toggles (inverts) every bit in the given range.
- `fn contains_all_in_range<T>(self: &Self, range: T) -> bool` - Checks if the bitset contains every bit in the given range.
- `fn contains_any_in_range<T>(self: &Self, range: T) -> bool` - Checks if the bitset contains at least one set bit in the given range.
- `fn as_slice(self: &Self) -> &[Block]` - View the bitset as a slice of `Block` blocks
- `fn as_mut_slice(self: & mut Self) -> & mut [Block]` - View the bitset as a mutable slice of `Block` blocks. Writing past the bitlength in the last
- `fn ones(self: &Self) -> Ones` - Iterates over all enabled bits.
- `fn into_ones(self: Self) -> IntoOnes` - Iterates over all enabled bits.
- `fn zeroes(self: &Self) -> Zeroes` - Iterates over all disabled bits.
- `fn intersection<'a>(self: &'a Self, other: &'a FixedBitSet) -> Intersection<'a>` - Returns a lazy iterator over the intersection of two `FixedBitSet`s
- `fn union<'a>(self: &'a Self, other: &'a FixedBitSet) -> Union<'a>` - Returns a lazy iterator over the union of two `FixedBitSet`s.
- `fn difference<'a>(self: &'a Self, other: &'a FixedBitSet) -> Difference<'a>` - Returns a lazy iterator over the difference of two `FixedBitSet`s. The difference of `a`
- `fn symmetric_difference<'a>(self: &'a Self, other: &'a FixedBitSet) -> SymmetricDifference<'a>` - Returns a lazy iterator over the symmetric difference of two `FixedBitSet`s.
- `fn union_with(self: & mut Self, other: &FixedBitSet)` - In-place union of two `FixedBitSet`s.
- `fn intersect_with(self: & mut Self, other: &FixedBitSet)` - In-place intersection of two `FixedBitSet`s.
- `fn difference_with(self: & mut Self, other: &FixedBitSet)` - In-place difference of two `FixedBitSet`s.
- `fn symmetric_difference_with(self: & mut Self, other: &FixedBitSet)` - In-place symmetric difference of two `FixedBitSet`s.
- `fn union_count(self: &Self, other: &FixedBitSet) -> usize` - Computes how many bits would be set in the union between two bitsets.
- `fn intersection_count(self: &Self, other: &FixedBitSet) -> usize` - Computes how many bits would be set in the intersection between two bitsets.
- `fn difference_count(self: &Self, other: &FixedBitSet) -> usize` - Computes how many bits would be set in the difference between two bitsets.
- `fn symmetric_difference_count(self: &Self, other: &FixedBitSet) -> usize` - Computes how many bits would be set in the symmetric difference between two bitsets.
- `fn is_disjoint(self: &Self, other: &FixedBitSet) -> bool` - Returns `true` if `self` has no elements in common with `other`. This
- `fn is_subset(self: &Self, other: &FixedBitSet) -> bool` - Returns `true` if the set is a subset of another, i.e. `other` contains
- `fn is_superset(self: &Self, other: &FixedBitSet) -> bool` - Returns `true` if the set is a superset of another, i.e. `self` contains

**Traits:** Send, Eq, Sync

**Trait Implementations:**

- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: &Self)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **FromIterator**
  - `fn from_iter<I>(src: I) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Extend**
  - `fn extend<I>(self: & mut Self, src: I)`
- **Index**
  - `fn index(self: &Self, bit: usize) -> &bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: &Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: &Self)`



## fixedbitset::Intersection

*Struct*

An iterator producing elements in the intersection of two sets.

This struct is created by the [`FixedBitSet::intersection`] method.

**Generic Parameters:**
- 'a

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## fixedbitset::IntoOnes

*Struct*

**Methods:**

- `fn last_positive_bit_and_unset(n: & mut Block) -> usize` - Clears the least significant set bit and returns its index.

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## fixedbitset::Ones

*Struct*

An  iterator producing the indices of the set bit in a set.

This struct is created by the [`FixedBitSet::ones`] method.

**Generic Parameters:**
- 'a

**Methods:**

- `fn last_positive_bit_and_unset(n: & mut usize) -> usize` - Clears the least significant set bit and returns its index.

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## fixedbitset::SymmetricDifference

*Struct*

An iterator producing elements in the symmetric difference of two sets.

This struct is created by the [`FixedBitSet::symmetric_difference`] method.

**Generic Parameters:**
- 'a

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## fixedbitset::Union

*Struct*

An iterator producing elements in the union of two sets.

This struct is created by the [`FixedBitSet::union`] method.

**Generic Parameters:**
- 'a

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## fixedbitset::Zeroes

*Struct*

An  iterator producing the indices of the unset bit in a set.

This struct is created by the [`FixedBitSet::zeroes`] method.

**Generic Parameters:**
- 'a

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



