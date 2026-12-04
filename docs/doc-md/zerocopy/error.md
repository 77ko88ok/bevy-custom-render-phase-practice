**zerocopy > error**

# Module: error

## Contents

**Structs**

- [`AlignmentError`](#alignmenterror) - The error emitted if the conversion source is improperly aligned.
- [`AllocError`](#allocerror) - The error type of a failed allocation.
- [`SizeError`](#sizeerror) - The error emitted if the conversion source is of incorrect size.
- [`ValidityError`](#validityerror) - The error emitted if the conversion source contains invalid data.

**Enums**

- [`ConvertError`](#converterror) - Zerocopy's generic error type.

**Type Aliases**

- [`AlignedTryCastError`](#alignedtrycasterror) - The error type of well-aligned, fallible casts.
- [`CastError`](#casterror) - The error type of reference conversions.
- [`TryCastError`](#trycasterror) - The error type of fallible reference conversions.
- [`TryReadError`](#tryreaderror) - The error type of fallible read-conversions.

---

## zerocopy::error::AlignedTryCastError

*Type Alias*: `ConvertError<core::convert::Infallible, SizeError<Src, Dst>, ValidityError<Src, Dst>>`

The error type of well-aligned, fallible casts.

This is like [`TryCastError`], but for casts that are always well-aligned.
It is identical to `TryCastError`, except that its alignment error is
[`Infallible`].

As of this writing, none of zerocopy's API produces this error directly.
However, it is useful since it permits users to infallibly discard alignment
errors when they can prove statically that alignment errors are impossible.

# Examples

```
use core::convert::Infallible;
use zerocopy::*;
# use zerocopy_derive::*;

#[derive(TryFromBytes, KnownLayout, Unaligned, Immutable)]
#[repr(C, packed)]
struct Bools {
    one: bool,
    two: bool,
    many: [bool],
}

impl Bools {
    fn parse(bytes: &[u8]) -> Result<&Bools, AlignedTryCastError<&[u8], Bools>> {
        // Since `Bools: Unaligned`, we can infallibly discard
        // the alignment error.
        Bools::try_ref_from_bytes(bytes).map_err(Into::into)
    }
}
```



## zerocopy::error::AlignmentError

*Struct*

The error emitted if the conversion source is improperly aligned.

**Generic Parameters:**
- Src
- Dst

**Methods:**

- `fn into_src(self: Self) -> Src` - Produces the source underlying the failed conversion.
- `fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> AlignmentError<NewSrc, Dst>` - Maps the source value associated with the conversion error.

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## zerocopy::error::AllocError

*Struct*

The error type of a failed allocation.

This type is intended to be deprecated in favor of the standard library's
[`AllocError`] type once it is stabilized. When that happens, this type will
be replaced by a type alias to the standard library type. We do not intend
to treat this as a breaking change; users who wish to avoid breakage should
avoid writing code which assumes that this is *not* such an alias. For
example, implementing the same trait for both types will result in an impl
conflict once this type is an alias.

[`AllocError`]: https://doc.rust-lang.org/alloc/alloc/struct.AllocError.html

**Unit Struct**

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerocopy::error::CastError

*Type Alias*: `ConvertError<AlignmentError<Src, Dst>, SizeError<Src, Dst>, core::convert::Infallible>`

The error type of reference conversions.

Reference conversions, like [`FromBytes::ref_from_bytes`] may emit
[alignment](AlignmentError) and [size](SizeError) errors.



## zerocopy::error::ConvertError

*Enum*

Zerocopy's generic error type.

Generally speaking, zerocopy's conversions may fail for one of up to three
reasons:
- [`AlignmentError`]: the conversion source was improperly aligned
- [`SizeError`]: the conversion source was of incorrect size
- [`ValidityError`]: the conversion source contained invalid data

However, not all conversions produce all errors. For instance,
[`FromBytes::ref_from_bytes`] may fail due to alignment or size issues, but
not validity issues. This generic error type captures these
(im)possibilities via parameterization: `A` is parameterized with
[`AlignmentError`], `S` is parameterized with [`SizeError`], and `V` is
parameterized with [`Infallible`].

Zerocopy never uses this type directly in its API. Rather, we provide three
pre-parameterized aliases:
- [`CastError`]: the error type of reference conversions
- [`TryCastError`]: the error type of fallible reference conversions
- [`TryReadError`]: the error type of fallible read conversions

**Generic Parameters:**
- A
- S
- V

**Variants:**
- `Alignment(A)` - The conversion source was improperly aligned.
- `Size(S)` - The conversion source was of incorrect size.
- `Validity(V)` - The conversion source contained invalid data.

**Methods:**

- `fn into_src(self: Self) -> Src` - Produces the source underlying the failed conversion.
- `fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> CastError<NewSrc, Dst>` - Maps the source value associated with the conversion error.
- `fn into_src(self: Self) -> Src` - Produces the source underlying the failed conversion.
- `fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> TryCastError<NewSrc, Dst>` - Maps the source value associated with the conversion error.
- `fn into_src(self: Self) -> Src` - Produces the source underlying the failed conversion.
- `fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> TryReadError<NewSrc, Dst>` - Maps the source value associated with the conversion error.

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(err: SizeError<Src, Dst>) -> Self`
- **From**
  - `fn from(err: ConvertError<AlignmentError<Src, Dst>, S, V>) -> ConvertError<Infallible, S, V>` - Infallibly discards the alignment error from this `ConvertError` since
- **From**
  - `fn from(err: ValidityError<Src, Dst>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(err: AlignmentError<Src, Dst>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zerocopy::error::SizeError

*Struct*

The error emitted if the conversion source is of incorrect size.

**Generic Parameters:**
- Src
- Dst

**Methods:**

- `fn into_src(self: Self) -> Src` - Produces the source underlying the failed conversion.
- `fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> SizeError<NewSrc, Dst>` - Maps the source value associated with the conversion error.

**Traits:** Eq, Error

**Trait Implementations:**

- **From**
  - `fn from(err: CastError<Src, Dst>) -> SizeError<Src, Dst>` - Infallibly extracts the [`SizeError`] from this `CastError` since `Dst`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## zerocopy::error::TryCastError

*Type Alias*: `ConvertError<AlignmentError<Src, Dst>, SizeError<Src, Dst>, ValidityError<Src, Dst>>`

The error type of fallible reference conversions.

Fallible reference conversions, like [`TryFromBytes::try_ref_from_bytes`]
may emit [alignment](AlignmentError), [size](SizeError), and
[validity](ValidityError) errors.



## zerocopy::error::TryReadError

*Type Alias*: `ConvertError<core::convert::Infallible, SizeError<Src, Dst>, ValidityError<Src, Dst>>`

The error type of fallible read-conversions.

Fallible read-conversions, like [`TryFromBytes::try_read_from_bytes`] may
emit [size](SizeError) and [validity](ValidityError) errors, but not
alignment errors.



## zerocopy::error::ValidityError

*Struct*

The error emitted if the conversion source contains invalid data.

**Generic Parameters:**
- Src
- Dst

**Methods:**

- `fn into_src(self: Self) -> Src` - Produces the source underlying the failed conversion.
- `fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> ValidityError<NewSrc, Dst>` - Maps the source value associated with the conversion error.

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



