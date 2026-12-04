**font_types > offset**

# Module: offset

## Contents

**Structs**

- [`Nullable`](#nullable) - An offset of a given width for which NULL (zero) is a valid value.
- [`Offset16`](#offset16) - A16-bit offset to a table.
- [`Offset24`](#offset24) - A24-bit offset to a table.
- [`Offset32`](#offset32) - A32-bit offset to a table.

---

## font_types::offset::Nullable

*Struct*

An offset of a given width for which NULL (zero) is a valid value.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn is_null(self: &Self) -> bool`
- `fn offset(self: &Self) -> &T` - Return a reference to the inner offset

**Traits:** Copy, Zeroable, Eq, AnyBitPattern

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Scalar**
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
  - `fn to_raw(self: Self) -> <Self as >::Raw`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &u32) -> bool`



## font_types::offset::Offset16

*Struct*

A16-bit offset to a table.

Specific offset fields may or may not permit NULL values; however we
assume that errors are possible, and expect the caller to handle
the `None` case.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u16) -> Self` - Create a new offset.
- `fn is_null(self: Self) -> bool` - Return `true` if this offset is null.
- `fn to_u32(self: Self) -> u32`

**Traits:** Zeroable, Eq, Copy, AnyBitPattern

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &u32) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Scalar**
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
  - `fn to_raw(self: Self) -> <Self as >::Raw`



## font_types::offset::Offset24

*Struct*

A24-bit offset to a table.

Specific offset fields may or may not permit NULL values; however we
assume that errors are possible, and expect the caller to handle
the `None` case.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: Uint24) -> Self` - Create a new offset.
- `fn is_null(self: Self) -> bool` - Return `true` if this offset is null.
- `fn to_u32(self: Self) -> u32`

**Traits:** Zeroable, Eq, Copy, AnyBitPattern

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &u32) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Scalar**
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
  - `fn to_raw(self: Self) -> <Self as >::Raw`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## font_types::offset::Offset32

*Struct*

A32-bit offset to a table.

Specific offset fields may or may not permit NULL values; however we
assume that errors are possible, and expect the caller to handle
the `None` case.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u32) -> Self` - Create a new offset.
- `fn is_null(self: Self) -> bool` - Return `true` if this offset is null.
- `fn to_u32(self: Self) -> u32`

**Traits:** AnyBitPattern, Zeroable, Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &u32) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Scalar**
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
  - `fn to_raw(self: Self) -> <Self as >::Raw`



