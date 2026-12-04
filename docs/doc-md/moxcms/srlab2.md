**moxcms > srlab2**

# Module: srlab2

## Contents

**Structs**

- [`Srlab2`](#srlab2)

---

## moxcms::srlab2::Srlab2

*Struct*

**Fields:**
- `l: f32`
- `a: f32`
- `b: f32`

**Methods:**

- `fn new(l: f32, a: f32, b: f32) -> Srlab2`
- `fn from_xyz(xyz: Xyz) -> Srlab2`
- `fn to_xyz(self: &Self) -> Xyz`

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



