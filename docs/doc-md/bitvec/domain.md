**bitvec > domain**

# Module: domain

## Contents

**Structs**

- [`PartialElement`](#partialelement) - # Partially-Owned Memory Element

**Enums**

- [`BitDomain`](#bitdomain) - # Bit-Slice Partitioning
- [`Domain`](#domain) - # Bit-Slice Element Partitioning

---

## bitvec::domain::BitDomain

*Enum*

# Bit-Slice Partitioning

This enum partitions a bit-slice into its head- and tail- edge bit-slices, and
its interior body bit-slice, according to the definitions laid out in the module
documentation.

It fragments a [`BitSlice`] into smaller `BitSlice`s, and allows the interior
bit-slice to become `::Unalias`ed. This is useful when you need to retain a
bit-slice view of memory, but wish to remove synchronization costs imposed by a
prior call to [`.split_at_mut()`] for as much of the bit-slice as possible.

## Why Not `Option`?

The `Enclave` variant always contains as its single field the exact bit-slice
that created the `Enclave`. As such, this type is easily replaceäble with an
`Option` of the `Region` variant, which when `None` is understood to be the
original.

This exists as a dedicated enum, even with a technically useless variant, in
order to mirror the shape of the element-domain enum. This type should be
understood as a shortcut to the end result of splitting by element-domain, then
mapping each `PartialElement` and slice back into `BitSlice`s, rather than
testing whether a bit-slice can be split on alias boundaries.

You can get the alternate behavior, of testing whether or not a bit-slice can be
split into a `Region` or is unsplittable, by calling `.bit_domain().region()`
to produce exactly such an `Option`.

[`BitSlice`]: crate::slice::BitSlice
[`.split_at_mut()`]: crate::slice::BitSlice::split_at_mut

**Generic Parameters:**
- 'a
- M
- T
- O

**Variants:**
- `Enclave(wyz::Reference<'a, M, crate::slice::BitSlice<T, O>>)` - Indicates that a bit-slice’s contents are entirely in the interior
- `Region{ head: wyz::Reference<'a, M, crate::slice::BitSlice<T, O>>, body: wyz::Reference<'a, M, crate::slice::BitSlice<<T as >::Unalias, O>>, tail: wyz::Reference<'a, M, crate::slice::BitSlice<T, O>> }` - Indicates that a bit-slice’s contents touch an element edge.

**Methods:**

- `fn enclave(self: Self) -> Option<Reference<'a, M, BitSlice<T, O>>>` - Attempts to unpack the bit-domain as an [`Enclave`] variant. This is
- `fn region(self: Self) -> Option<(Reference<'a, M, BitSlice<T, O>>, Reference<'a, M, BitSlice<<T as >::Unalias, O>>, Reference<'a, M, BitSlice<T, O>>)>` - Attempts to unpack the bit-domain as a [`Region`] variant. This is just

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bitvec::domain::Domain

*Enum*

# Bit-Slice Element Partitioning

This structure provides the bridge between bit-precision memory modeling and
element-precision memory manipulation. It allows a bit-slice to provide a safe
and correct view of the underlying memory elements, without exposing the values,
or permitting mutation, of bits outside a bit-slice’s control but within the
elements the bit-slice uses.

Nearly all memory access that is not related to single-bit access goes through
this structure, and it is highly likely to be in your hot path. Its code is a
perpetual topic of optimization, and improvements are always welcome.

This is essentially a fully-decoded `BitSpan` handle, in that it addresses
memory elements directly and contains the bit-masks needed to selectively
interact with them. It is therefore by necessity a large structure, and is
usually only alive for a short time. It has a minimal API, as most of its
logical operations are attached to `BitSlice`, and merely route through it.

If your application cannot afford the cost of repeated `Domain` construction,
please [file an issue][0].

## Memory Model and Variants

A given `BitSlice` has essentially two possibilities for where it resides in
real memory:

- it can reside entirely in the interior of a exactly one memory element,
  touching neither edge bit, or
- it can touch at least one edge bit of zero or more elements.

These states correspond to the `Enclave` and `Region` variants, respectively.

When a `BitSlice` has only partial control of a given memory element, that
element can only be accessed through the bit-slice’s provenance by a
[`PartialElement`] handle. This handle is an appropriately-guarded reference to
the underlying element, as well as mask information needed to interact with the
raw bits and to manipulate the numerical contents. Each `PartialElement` guard
carries permissions for *its own bits* within the guarded element, independently
of any other handle that may access the element, and all handles are
appropriately synchronized with each other to prevent race conditions.

The `Enclave` variant is a single `PartialElement`. The `Region` variant is more
complex. It has:

1. an optional `PartialElement` for the case where the bit-slice only partially
   occupies the lowest-addressed memory element it governs, starting after
   bit-index 0 and extending up to the maximal bit-index,
1. a slice of zero or more fully-occupied memory elements,
1. an optional `PartialElement` for the case where it only partially occupies
   the highest-addressed memory element it governs, starting at bit-index 0 and
   ending before the maximal.

## Usage

Once created, match upon a `Domain` to access its fields. Each `PartialElement`
has a [`.load_value()`][`PartialElement::load_value`] method that produces its
stored value (with all ungoverned bits cleared to 0), and a `.store_value()`
that writes into its governed bits. If present, the fully-occupied slice can be
used as normal.

[0]: https://github.com/bitvecto-rs/bitvec/issues/new
[`PartialElement`]: crate::domain::PartialElement
[`PartialElement::load_value`]: crate::domain::PartialElement::load_value

**Generic Parameters:**
- 'a
- M
- T
- O

**Variants:**
- `Enclave(PartialElement<'a, M, T, O>)` - Indicates that a bit-slice’s contents are entirely in the interior
- `Region{ head: Option<PartialElement<'a, M, T, O>>, body: wyz::Reference<'a, M, [<T as >::Unalias]>, tail: Option<PartialElement<'a, M, T, O>> }` - Indicates that a bit-slice’s contents touch an element edge.

**Methods:**

- `fn enclave(self: Self) -> Option<PartialElement<'a, M, T, O>>` - Attempts to unpack the bit-domain as an [`Enclave`] variant. This is
- `fn region(self: Self) -> Option<(Option<PartialElement<'a, M, T, O>>, Reference<'a, M, [<T as >::Unalias]>, Option<PartialElement<'a, M, T, O>>)>` - Attempts to unpack the bit-domain as a [`Region`] variant. This is just
- `fn into_bit_domain(self: Self) -> BitDomain<'a, M, T, O>` - Converts the element-wise `Domain` into the equivalent `BitDomain`.

**Traits:** Copy, FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bitvec::domain::PartialElement

*Struct*

# Partially-Owned Memory Element

This type is a guarded reference to memory that permits interacting with it as
an integer, but only allows views to the section of the integer that the
producing handle has permission to observe. Unlike the `BitSafe` type family in
the [`access`] module, it is not a transparent wrapper that can be used for
reference conversion; it is a “heavy reference” that carries the mask and

## Type Parameters

- `T`: The type, including register width and alias information, of the
  bit-slice handle that created it.
- `O`: This propagates the bit-ordering type used by the [`BitSlice`] handle
  that created it.

## Lifetime

This carries the lifetime of the bit-slice handle that created it.

## Usage

This structure is only created as part of the [`Domain`] region descriptions,
and refers to partially-occupied edge elements. The underlying referent memory
can be read with `.load_value()` or written with `.store_value()`, and the
appropriate masking will be applied in order to restrict access to only the
permitted bits.

[`access`]: crate::access
[`BitSlice`]: crate::slice::BitSlice
[`Domain`]: Domain

**Generic Parameters:**
- 'a
- M
- T
- O

**Methods:**

- `fn store_value(self: & mut Self, value: <T as >::Mem) -> <T as >::Mem` - Stores a value through `self` after masking away extra bits.
- `fn invert(self: & mut Self) -> <T as >::Mem` - Inverts the value of each bit governed by the partial-element.
- `fn clear(self: & mut Self) -> <T as >::Mem` - Clears all bits governed by the partial-element to `0`.
- `fn set(self: & mut Self) -> <T as >::Mem` - Sets all bits governed by the partial-element to `1`.
- `fn store_value_aliased(self: &Self, value: <T as >::Mem) -> <T as >::Mem` - Performs a store operation on a partial-element whose bits might be
- `fn load_value(self: &Self) -> <T as >::Mem` - Fetches the value stored through `self` and masks away extra bits.
- `fn head(self: &Self) -> BitIdx<<T as >::Mem>` - Gets the starting index of the live bits in the element.
- `fn tail(self: &Self) -> BitEnd<<T as >::Mem>` - Gets the ending index of the live bits in the element.
- `fn bounds(self: &Self) -> (BitIdx<<T as >::Mem>, BitEnd<<T as >::Mem>)` - Gets the semantic head and tail indices that constrain which bits of the
- `fn mask(self: &Self) -> BitMask<<T as >::Mem>` - Gets the bit-mask over all accessible bits.
- `fn into_bitslice(self: Self) -> Reference<'a, M, BitSlice<T, O>>` - Converts the partial element into a bit-slice over its governed bits.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



