**font_types > version**

# Module: version

## Contents

**Structs**

- [`MajorMinor`](#majorminor) - A type representing a major, minor version pair.
- [`Version16Dot16`](#version16dot16) - A legacy 16/16 version encoding

**Traits**

- [`Compatible`](#compatible) - A trait for determining whether versions are compatible.

---

## font_types::version::Compatible

*Trait*

A trait for determining whether versions are compatible.

**Methods:**

- `compatible`: return `true` if this version is field-compatible with `other`.



## font_types::version::MajorMinor

*Struct*

A type representing a major, minor version pair.

This is not part of [the spec][spec], but versions in the spec are frequently
represented as a `major_version`, `minor_version` pair. This type encodes
those as a single type, which is useful for some of the generated code that
parses out a version.

[spec]: https://learn.microsoft.com/en-us/typography/opentype/spec/otff#table-version-numbers

**Fields:**
- `major: u16` - The major version number
- `minor: u16` - The minor version number

**Methods:**

- `fn new(major: u16, minor: u16) -> Self` - Create a new version with major and minor parts.
- `fn to_be_bytes(self: Self) -> [u8; 4]` - The representation of this version as a big-endian byte array.

**Traits:** Copy, AnyBitPattern, Zeroable, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Scalar**
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
  - `fn to_raw(self: Self) -> <Self as >::Raw`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Compatible**
  - `fn compatible(self: &Self, other: (u16, u16)) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Compatible**
  - `fn compatible(self: &Self, other: Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## font_types::version::Version16Dot16

*Struct*

A legacy 16/16 version encoding
Packed 32-bit value with major and minor version numbers.

This is a legacy type with an unusual representation. See [the spec][spec] for
additional details.

[spec]: https://learn.microsoft.com/en-us/typography/opentype/spec/otff#table-version-numbers

**Tuple Struct**: `()`

**Methods:**

- `fn new(major: u16, minor: u16) -> Self` - Create a new version with the provided major and minor parts.
- `fn to_major_minor(self: Self) -> (u16, u16)` - Return the separate major & minor version numbers.
- `fn to_be_bytes(self: Self) -> [u8; 4]` - The representation of this version as a big-endian byte array.

**Traits:** AnyBitPattern, Zeroable, Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 4]`
  - `fn from_raw(raw: [u8; 4]) -> Self`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Compatible**
  - `fn compatible(self: &Self, other: Self) -> bool`
- **Compatible**
  - `fn compatible(self: &Self, other: (u16, u16)) -> bool`



