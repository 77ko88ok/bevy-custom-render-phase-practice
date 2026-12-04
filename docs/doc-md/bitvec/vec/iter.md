**bitvec > vec > iter**

# Module: vec::iter

## Contents

**Structs**

- [`Drain`](#drain) - # Draining Iteration
- [`Splice`](#splice) - # Splicing Iteration

---

## bitvec::vec::iter::Drain

*Struct*

# Draining Iteration

This structure iterates over a subset of a bit-vector, yielding each bit and
removing it completely from the source.

Each drain locks the bit-vector that created it until the drain is either
destroyed or forgotten. If a drain is leaked rather than being allowed to drop
normally, the source bit-vector is only guaranteed to have contents up to the
original start of the drain. All further contents are unspecified.

See [`BitVec::drain()`] for more details.

## Original

[`vec::Drain`](alloc::vec::Drain)

[`BitVec::drain()`]: crate::vec::BitVec::drain

**Generic Parameters:**
- 'a
- T
- O

**Methods:**

- `fn as_bitslice(self: &Self) -> &'a BitSlice<T, O>` - Views the unyielded bits remaining in the drain.
- `fn as_slice(self: &Self) -> &'a BitSlice<T, O>`

**Traits:** Sync, Send, FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **AsRef**
  - `fn as_ref(self: &Self) -> &BitSlice<T, O>`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`



## bitvec::vec::iter::Splice

*Struct*

# Splicing Iteration

This adapts a [`Drain`] to overwrite the drained section with the contents of
another iterator.

When this splice is destroyed, the drained section of the source bit-vector is
replaced with the contents of the replacement iterator. If the replacement is
not the same length as the drained section, then the bit-vector is resized to
fit.

See [`BitVec::splice()`] for more information.

## Original

[`vec::Splice`](alloc::vec::Splice)

[`BitVec::splice()`]: crate::vec::BitVec::splice

**Generic Parameters:**
- 'a
- T
- O
- I

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Drop**
  - `fn drop(self: & mut Self)`



