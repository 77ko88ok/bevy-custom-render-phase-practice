**font_types > glyph_id**

# Module: glyph_id

## Contents

**Structs**

- [`GlyphId`](#glyphid) - A 32-bit glyph identifier.
- [`GlyphId16`](#glyphid16) - A 16-bit glyph identifier.
- [`GlyphId24`](#glyphid24) - A 24-bit glyph identifier.
- [`TryFromGlyphIdError`](#tryfromglyphiderror) - The error type returned when a glyph identifier conversion fails.

---

## font_types::glyph_id::GlyphId

*Struct*

A 32-bit glyph identifier.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u32) -> Self` - Construct a new `GlyphId`.
- `fn to_u32(self: Self) -> u32` - The identifier as a u32.

**Traits:** Copy, AnyBitPattern, Eq, Zeroable, NoUninit

**Trait Implementations:**

- **From**
  - `fn from(value: GlyphId16) -> GlyphId`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: GlyphId24) -> GlyphId`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &GlyphId16) -> Option<core::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: u32) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &GlyphId16) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: u16) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## font_types::glyph_id::GlyphId16

*Struct*

A 16-bit glyph identifier.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u16) -> Self` - Construct a new `GlyphId16`.
- `fn to_u16(self: Self) -> u16` - The identifier as a u16.
- `fn to_u32(self: Self) -> u32` - The identifier as a u32.
- `fn to_be_bytes(self: Self) -> [u8; 2]`

**Traits:** NoUninit, Copy, AnyBitPattern, Eq, Zeroable

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &GlyphId) -> Option<core::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: u16) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &GlyphId) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(value: GlyphId) -> Result<Self, <Self as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## font_types::glyph_id::GlyphId24

*Struct*

A 24-bit glyph identifier.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u32) -> Self` - Construct a new `GlyphId24`, saturating on overflow.
- `fn checked_new(raw: u32) -> Option<Self>` - Construct a new `GlyphId24`, returning `None` on overflow.
- `fn to_u32(self: Self) -> u32` - The identifier as a u32.
- `fn to_be_bytes(self: Self) -> [u8; 3]`
- `fn from_be_bytes(bytes: [u8; 3]) -> Self`

**Traits:** Eq, Zeroable, NoUninit, Copy, AnyBitPattern

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(value: GlyphId) -> Result<Self, <Self as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 3]`
  - `fn from_raw(raw: [u8; 3]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`



## font_types::glyph_id::TryFromGlyphIdError

*Struct*

The error type returned when a glyph identifier conversion fails.

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



