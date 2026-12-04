**bitvec > index**

# Module: index

## Contents

**Structs**

- [`BitEnd`](#bitend) - # One-Bit-After Tail Index
- [`BitIdx`](#bitidx) - # Semantic Bit Index
- [`BitIdxError`](#bitidxerror) - # Bit Index Error
- [`BitMask`](#bitmask) - # Multi-Bit Selection Mask
- [`BitPos`](#bitpos) - # Bit Position
- [`BitSel`](#bitsel) - # One-Hot Bit Selection Mask

---

## bitvec::index::BitEnd

*Struct*

# One-Bit-After Tail Index

This is a semantic bit-index within *or one bit after* an `R` register. It is
the index of the first “dead” bit after a “live” region, and corresponds to the
similar half-open range concept in the Rust `Range` type or the LLVM memory
model, pointer values include the address one object past the end of a region.

It is a counter in the ring `0 ..= R::BITS` (note the inclusive high end). Like
[`BitIdx`], this is a virtual semantic index with no bearing on real memory
effects; unlike `BitIdx`, it can never be translated to real memory because it
does not describe real memory.

This type is necessary in order to preserve the distinction between a dead
memory address that is *not* part of a region and a live memory address that
*is* within a region. Additionally, it makes computation of region extension or
offsets easy. `BitIdx` is insufficient to this task, and produces off-by-one
errors when used in its stead.

## Type Parameters

- `R`: The register element that this dead-bit index governs.

## Validity

Values of this type are **required** to be in the range `0 ..= R::BITS`. Any
value greater than [`R::BITS`] makes the program invalid and will likely cause
either a crash or incorrect memory access.

## Construction

This type cannot be publicly constructed except by using the iterators provided
for testing.

[`BitIdx`]: crate::index::BitIdx
[`R::BITS`]: funty::Integral::BITS

**Generic Parameters:**
- R

**Methods:**

- `fn new(end: u8) -> Option<Self>` - Wraps a counter value as a known-good tail of an `R` register.
- `fn into_inner(self: Self) -> u8` - Removes the tail wrapper, leaving the internal counter.
- `fn range_from(from: BitIdx<R>) -> impl Trait` - Iterates over all tail indices at and after an inclusive starting point.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bitvec::index::BitIdx

*Struct*

# Semantic Bit Index

This type is a counter in the ring `0 .. R::BITS` and serves to mark a semantic
index within some register element. It is a virtual index, and is the stored
value used in pointer encodings to track region start information.

It is translated to a real index through the [`BitOrder`] trait. This virtual
index is the only counter that can be used for address computation, and once
lowered to an electrical index through [`BitOrder::at`], the electrical address
can only be used for setting up machine instructions.

## Type Parameters

- `R`: The register element that this index governs.

## Validity

Values of this type are **required** to be in the range `0 .. R::BITS`. Any
value not less than [`R::BITS`] makes the program invalid, and will likely cause
either a crash or incorrect memory access.

## Construction

This type can never be constructed outside of the `bitvec` crate. It is passed
in to [`BitOrder`] implementations, which may use it to construct electrical
position values from it. All values of this type constructed by `bitvec` are
known to be correct in their region; no other construction site can be trusted.

[`BitOrder`]: crate::order::BitOrder
[`BitOrder::at`]: crate::order::BitOrder::at
[`R::BITS`]: funty::Integral::BITS

**Generic Parameters:**
- R

**Methods:**

- `fn new(idx: u8) -> Result<Self, BitIdxError<R>>` - Wraps a counter value as a known-good index into an `R` register.
- `fn new_unchecked(idx: u8) -> Self` - Wraps a counter value as an assumed-good index into an `R` register.
- `fn into_inner(self: Self) -> u8` - Removes the index wrapper, leaving the internal counter.
- `fn next(self: Self) -> (Self, bool)` - Increments an index counter, wrapping at the back edge of the register.
- `fn prev(self: Self) -> (Self, bool)` - Decrements an index counter, wrapping at the front edge of the register.
- `fn position<O>(self: Self) -> BitPos<R>` - Computes the bit position corresponding to `self` under some ordering.
- `fn select<O>(self: Self) -> BitSel<R>` - Computes the bit selector corresponding to `self` under an ordering.
- `fn mask<O>(self: Self) -> BitMask<R>` - Computes the bit selector for `self` as an accessor mask.
- `fn range(self: Self, upto: BitEnd<R>) -> impl Trait` - Iterates over all indices between an inclusive start and exclusive end
- `fn range_all() -> impl Trait` - Iterates over all possible index values.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`



## bitvec::index::BitIdxError

*Struct*

# Bit Index Error

This type marks that a value is out of range to be used as an index within an
`R` element. It is likely never produced, as `bitvec` does not construct invalid
indices, but is provided for completeness and to ensure that in the event of
this error occurring, the diagnostic information is useful.

**Generic Parameters:**
- R

**Methods:**

- `fn into_inner(self: Self) -> u8` - Removes the error wrapper, leaving the internal counter.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bitvec::index::BitMask

*Struct*

# Multi-Bit Selection Mask

Unlike [`BitSel`], which enforces a strict one-hot mask encoding, this type
permits any number of bits to be set or cleared. This is used to accumulate
selections for batched operations on a register in real memory.

## Type Parameters

- `R`: The register element that this mask governs.

## Construction

This must only be constructed by combining `BitSel` selection masks produced
through the accepted chains of custody beginning with [`BitIdx`] values.
Bit-masks not constructed in this manner are not guaranteed to be correct in the
caller’s context and may lead to incorrect memory behaviors.

[`BitIdx`]: crate::index::BitIdx
[`BitSel`]: crate::index::BitSel

**Generic Parameters:**
- R

**Methods:**

- `fn new(mask: R) -> Self` - Wraps any `R` value as a bit-mask.
- `fn into_inner(self: Self) -> R` - Removes the mask wrapper, leaving the internal value.
- `fn test(self: &Self, sel: BitSel<R>) -> bool` - Tests if a mask contains a given selector bit.
- `fn insert(self: & mut Self, sel: BitSel<R>)` - Inserts a selector bit into a mask.
- `fn combine(self: Self, sel: BitSel<R>) -> Self` - Creates a new mask with a selector bit activated.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **BitAnd**
  - `fn bitand(self: Self, rhs: R) -> <Self as >::Output`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitOr**
  - `fn bitor(self: Self, rhs: R) -> <Self as >::Output`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`



## bitvec::index::BitPos

*Struct*

# Bit Position

This is a position counter of a real bit in an `R` memory element.

Like [`BitIdx`], it is a counter in the ring `0 .. R::BITS`. It marks a real bit
in memory, and is the shift distance in the expression `1 << n`. It can only be
produced by applying [`BitOrder::at`] to an existing `BitIdx` produced by
`bitvec`.

## Type Parameters

- `R`: The register element that this position governs.

## Validity

Values of this type are **required** to be in the range `0 .. R::BITS`. Any
value not less than [`R::BITS`] makes the program invalid, and will likely cause
either a crash or incorrect memory access.

## Construction

This type is publicly constructible, but is only correct to do so within an
implementation of `BitOrder::at`. `bitvec` will only request its creation
through that trait implementation, and has no sites that can publicly accept
untrusted values.

[`BitIdx`]: crate::index::BitIdx
[`BitOrder::at`]: crate::order::BitOrder::at
[`R::BITS`]: funty::Integral::BITS

**Generic Parameters:**
- R

**Methods:**

- `fn new(pos: u8) -> Option<Self>` - Wraps a counter value as a known-good position within an `R` register.
- `fn new_unchecked(pos: u8) -> Self` - Wraps a counter value as an assumed-good position within an `R`
- `fn into_inner(self: Self) -> u8` - Removes the position wrapper, leaving the internal counter.
- `fn select(self: Self) -> BitSel<R>` - Computes the bit selector corresponding to `self`.
- `fn mask(self: Self) -> BitMask<R>` - Computes the bit selector for `self` as an accessor mask.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bitvec::index::BitSel

*Struct*

# One-Hot Bit Selection Mask

This type selects exactly one bit in a register. It is a [`BitPos`] shifted from
a counter to a selector, and is used to apply test and write operations to real
memory.

## Type Parameters

- `R`: The register element this selector governs.

## Validity

Values of this type are **required** to have exactly one bit set and all others
cleared. Any other value makes the program incorrect, and will cause memory
corruption.

## Construction

This type is only constructed from `BitPos`, and is always equivalent to
`1 << BitPos`.

The chain of custody from known-good [`BitIdx`] values, through proven-good
[`BitOrder`] implementations, into `BitPos` and then `BitSel` proves that values
of this type are always correct to apply to real memory.

[`BitIdx`]: crate::index::BitIdx
[`BitOrder`]: crate::order::BitOrder
[`BitPos`]: crate::index::BitPos

**Generic Parameters:**
- R

**Methods:**

- `fn new(sel: R) -> Option<Self>` - Wraps a selector value as a known-good selection in an `R` register.
- `fn new_unchecked(sel: R) -> Self` - Wraps a selector value as an assumed-good selection in an `R` register.
- `fn into_inner(self: Self) -> R` - Removes the one-hot selection wrapper, leaving the internal mask.
- `fn mask(self: Self) -> BitMask<R>` - Computes a bit-mask for `self`. This is a type-cast.
- `fn range_all() -> impl Trait` - Iterates over all possible selector values.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



