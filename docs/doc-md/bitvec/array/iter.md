**bitvec > array > iter**

# Module: array::iter

## Contents

**Structs**

- [`IntoIter`](#intoiter) - # Bit-Array Iteration

---

## bitvec::array::iter::IntoIter

*Struct*

# Bit-Array Iteration

This structure wraps a bit-array and provides by-value iteration of the bits it
contains.

## Original

[`array::IntoIter`](core::array::IntoIter)

**Generic Parameters:**
- A
- O

**Methods:**

- `fn new(array: BitArray<A, O>) -> Self` - Converts a bit-array into its iterator.
- `fn as_bitslice(self: &Self) -> &BitSlice<<A as >::Store, O>` - Views the remaining unyielded bits in the iterator.
- `fn as_slice(self: &Self) -> &BitSlice<<A as >::Store, O>`
- `fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>` - Mutably views the remaining unyielded bits in the iterator.
- `fn as_mut_slice(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>`

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



