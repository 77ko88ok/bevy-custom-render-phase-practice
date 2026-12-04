**euclid > angle**

# Module: angle

## Contents

**Structs**

- [`Angle`](#angle) - An angle in radians

---

## euclid::angle::Angle

*Struct*

An angle in radians

**Generic Parameters:**
- T

**Fields:**
- `radians: T`

**Methods:**

- `fn radians(radians: T) -> Self`
- `fn get(self: Self) -> T`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



