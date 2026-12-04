**font_types > fword**

# Module: fword

## Contents

**Structs**

- [`FWord`](#fword) - 16-bit signed quantity in font design units.
- [`UfWord`](#ufword) - 16-bit unsigned quantity in font design units.

---

## font_types::fword::FWord

*Struct*

16-bit signed quantity in font design units.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: i16) -> Self`
- `fn to_i16(self: Self) -> i16`
- `fn to_fixed(self: Self) -> Fixed` - Converts this number to a 16.16 fixed point value.
- `fn apply_delta(self: Self, delta: F48Dot16) -> f32` - Applies an item variation delta, returning the varied value as a
- `fn to_be_bytes(self: Self) -> [u8; 2]` - The representation of this number as a big-endian byte array.

**Traits:** AnyBitPattern, Zeroable, Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(src: i16) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## font_types::fword::UfWord

*Struct*

16-bit unsigned quantity in font design units.

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u16) -> Self`
- `fn to_u16(self: Self) -> u16`
- `fn to_fixed(self: Self) -> Fixed` - Converts this number to a 16.16 fixed point value.
- `fn apply_delta(self: Self, delta: F48Dot16) -> f32` - Applies an item variation delta, returning the varied value as a
- `fn to_be_bytes(self: Self) -> [u8; 2]` - The representation of this number as a big-endian byte array.

**Traits:** Zeroable, Eq, Copy, AnyBitPattern

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(src: u16) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`



