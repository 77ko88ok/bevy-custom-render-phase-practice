**font_types > name_id**

# Module: name_id

## Contents

**Structs**

- [`NameId`](#nameid) - Identifier for an informational string (or name).

---

## font_types::name_id::NameId

*Struct*

Identifier for an informational string (or name).

A set of predefined identifiers exist for accessing names and other various metadata
about the font and those are provided as associated constants on this type.

IDs 26 to 255, inclusive, are reserved for future standard names. IDs 256 to 32767,
inclusive, are reserved for font-specific names such as those referenced by a font's
layout features.

For more detail, see <https://learn.microsoft.com/en-us/typography/opentype/spec/name#name-ids>

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u16) -> Self` - Create a new identifier from a raw u16 value.
- `fn predefined() -> impl Trait` - Returns an iterator over the set of predefined identifiers according to the
- `fn to_u16(self: Self) -> u16` - Return the identifier as a u16.
- `fn is_reserved(self: Self) -> bool` - Returns `true` if self is in the range `0..=255` (reserved for standard names.)
- `fn checked_add(self: Self, rhs: u16) -> Option<Self>` - Returns a new `NameId` by adding `rhs` to the current value.
- `fn to_be_bytes(self: Self) -> [u8; 2]` - Return the memory representation of this identifier as a byte array in big-endian

**Traits:** Zeroable, Copy, Eq, AnyBitPattern

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`
- **From**
  - `fn from(value: u16) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`



