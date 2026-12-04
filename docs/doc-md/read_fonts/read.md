**read_fonts > read**

# Module: read

## Contents

**Enums**

- [`ReadError`](#readerror) - An error that occurs when reading font data

**Traits**

- [`ComputeSize`](#computesize) - A type that can compute its size at runtime, based on some input.
- [`FontRead`](#fontread) - A type that can be read from raw table data.
- [`FontReadWithArgs`](#fontreadwithargs) - A trait for types that require external data in order to be constructed.
- [`ReadArgs`](#readargs) - A trait for a type that needs additional arguments to be read.
- [`VarSize`](#varsize) - A trait for types that have variable length.

---

## read_fonts::read::ComputeSize

*Trait*

A type that can compute its size at runtime, based on some input.

For types with a constant size, see [`FixedSize`] and
for types which store their size inline, see [`VarSize`].

**Methods:**

- `compute_size`: Compute the number of bytes required to represent this type.



## read_fonts::read::FontRead

*Trait*

A type that can be read from raw table data.

This trait is implemented for all font tables that are self-describing: that
is, tables that do not require any external state in order to interpret their
underlying bytes. (Tables that require external state implement
[`FontReadWithArgs`] instead)

**Methods:**

- `read`: Read an instance of `Self` from the provided data, performing validation.



## read_fonts::read::FontReadWithArgs

*Trait*

A trait for types that require external data in order to be constructed.

You should not need to use this directly; it is intended to be used from
generated code. Any type that requires external arguments also has a custom
`read` constructor where you can pass those arguments like normal.

**Methods:**

- `read_with_args`: read an item, using the provided args.



## read_fonts::read::ReadArgs

*Trait*

A trait for a type that needs additional arguments to be read.

**Methods:**

- `Args`



## read_fonts::read::ReadError

*Enum*

An error that occurs when reading font data

**Variants:**
- `OutOfBounds`
- `InvalidFormat(i64)`
- `InvalidSfnt(u32)`
- `InvalidTtc(types::Tag)`
- `InvalidCollectionIndex(u32)`
- `InvalidArrayLen`
- `ValidationError`
- `NullOffset`
- `TableIsMissing(types::Tag)`
- `MetricIsMissing(types::Tag)`
- `MalformedData(&'static str)`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::read::VarSize

*Trait*

A trait for types that have variable length.

As a rule, these types have an initial length field.

For types with a constant size, see [`FixedSize`] and
for types which can pre-compute their size, see [`ComputeSize`].

**Methods:**

- `Size`: The type of the first (length) field of the item.



