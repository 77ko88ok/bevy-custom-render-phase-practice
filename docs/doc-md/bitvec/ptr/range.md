**bitvec > ptr > range**

# Module: ptr::range

## Contents

**Structs**

- [`BitPtrRange`](#bitptrrange) - # Bit-Pointer Range

---

## bitvec::ptr::range::BitPtrRange

*Struct*

# Bit-Pointer Range

This type is equivalent in purpose, but superior in functionality, to
`Range<BitPtr<M, T, O>>`. If the standard library stabilizes [`Step`], the trait
used to drive `Range` operations, then this type will likely be destroyed in
favor of an `impl Step for BitPtr` block and use of standard ranges.

Like [`Range`], this is a half-open set where the low bit-pointer selects the
first live bit in a span and the high bit-pointer selects the first dead bit
*after* the span.

This type is not capable of inspecting provenance, and has no requirement of its
own that both bit-pointers be derived from the same provenance region. It is
safe to construct and use with any pair of bit-pointers; however, the
bit-pointers it *produces* are, necessarily, `unsafe` to use.

## Original

[`Range<*bool>`][`Range`]

## Memory Representation

[`BitPtr`] is required to be `repr(packed)` in order to satisfy the [`BitRef`]
size optimizations. In order to stay minimally sized itself, this type has no
alignment requirement, and reading either bit-pointer *may* incur a misalignment
penalty. Reads are always safe and valid; they may merely be slow.

## Type Parameters

This takes the same type parameters as `BitPtr`, as it is simply a pair of
bit-pointers with range semantics.

[`BitPtr`]: crate::ptr::BitPtr
[`BitRef`]: crate::ptr::BitRef
[`Range`]: core::ops::Range
[`Step`]: core::iter::Step

**Generic Parameters:**
- M
- T
- O

**Fields:**
- `start: super::BitPtr<M, T, O>` - The lower, inclusive, bound of the range. The bit to which this points
- `end: super::BitPtr<M, T, O>` - The higher, exclusive, bound of the range. The bit to which this points

**Methods:**

- `fn from_range(_: Range<BitPtr<M, T, O>>) -> Self` - Explicitly converts a `Range<BitPtr>` into a `BitPtrRange`.
- `fn into_range(self: Self) -> Range<BitPtr<M, T, O>>` - Explicitly converts a `BitPtrRange` into a `Range<BitPtr>`.
- `fn is_empty(self: &Self) -> bool` - Tests if the range is empty (the distance between bit-pointers is `0`).
- `fn contains<M2, T2>(self: &Self, pointer: &BitPtr<M2, T2, O>) -> bool` - Tests if a given bit-pointer is contained within the range.

**Traits:** FusedIterator, Eq

**Trait Implementations:**

- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **From**
  - `fn from(range: Range<BitPtr<M, T, O>>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &BitPtrRange<M2, T2, O>) -> bool`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **RangeBounds**
  - `fn start_bound(self: &Self) -> Bound<&BitPtr<M, T, O>>`
  - `fn end_bound(self: &Self) -> Bound<&BitPtr<M, T, O>>`



