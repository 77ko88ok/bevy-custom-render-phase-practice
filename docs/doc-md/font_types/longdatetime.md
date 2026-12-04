**font_types > longdatetime**

# Module: longdatetime

## Contents

**Structs**

- [`LongDateTime`](#longdatetime) - A simple datetime type.

---

## font_types::longdatetime::LongDateTime

*Struct*

A simple datetime type.

This represented as a number of seconds since 12:00 midnight, January 1, 1904, UTC.

**Tuple Struct**: `()`

**Methods:**

- `fn new(secs: i64) -> Self` - Create with a number of seconds relative to 1904-01-01 00:00.
- `fn as_secs(self: &Self) -> i64` - The number of seconds since 00:00 1904-01-01, UTC.
- `fn to_be_bytes(self: Self) -> [u8; 8]` - The representation of this datetime as a big-endian byte array.

**Traits:** AnyBitPattern, Zeroable, Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 8]`
  - `fn from_raw(raw: [u8; 8]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



