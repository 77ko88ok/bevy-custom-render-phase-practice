**rectangle_pack > packed_location**

# Module: packed_location

## Contents

**Structs**

- [`PackedLocation`](#packedlocation) - Describes how and where an incoming rectangle was packed into the target bins

---

## rectangle_pack::packed_location::PackedLocation

*Struct*

Describes how and where an incoming rectangle was packed into the target bins

**Methods:**

- `fn x(self: &Self) -> u32`
- `fn y(self: &Self) -> u32`
- `fn z(self: &Self) -> u32`
- `fn width(self: &Self) -> u32`
- `fn height(self: &Self) -> u32`
- `fn depth(self: &Self) -> u32`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



