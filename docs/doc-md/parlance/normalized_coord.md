**parlance > normalized_coord**

# Module: normalized_coord

## Contents

**Structs**

- [`NormalizedCoord`](#normalizedcoord) - A normalized font coordinate.

---

## parlance::normalized_coord::NormalizedCoord

*Struct*

A normalized font coordinate.

This is a 16-bit fixed-point number with a 14-bit fractional part. For font coordinates, its
useful values are in the range -1.0..=1.0.

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits(bits: i16) -> Self` - Create a fixed-point value from the bit representation.
- `fn to_bits(self: Self) -> i16` - Create a fixed-point value from the bit representation.
- `fn to_f32(self: Self) -> f32` - The value of the normalized coordinate, represented as a floating-point number.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



