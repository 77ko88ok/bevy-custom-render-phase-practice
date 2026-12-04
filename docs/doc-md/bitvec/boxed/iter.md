**bitvec > boxed > iter**

# Module: boxed::iter

## Contents

**Structs**

- [`IntoIter`](#intoiter) -  An iterator over a `BitBox`.

---

## bitvec::boxed::iter::IntoIter

*Struct*

 An iterator over a `BitBox`.

## Original

[`vec::IntoIter`](alloc::vec::IntoIter)

**Generic Parameters:**
- T
- O

**Methods:**

- `fn as_bitslice(self: &Self) -> &BitSlice<T, O>` - Views the remaining unyielded bits as a bit-slice.
- `fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<T, O>` - Views the remaining unyielded bits as a mutable bit-slice.

**Traits:** Sync, Send, FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **AsRef**
  - `fn as_ref(self: &Self) -> &BitSlice<T, O>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



