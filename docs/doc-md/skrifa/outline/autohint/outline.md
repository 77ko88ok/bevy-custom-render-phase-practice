**skrifa > outline > autohint > outline**

# Module: outline::autohint::outline

## Contents

**Enums**

- [`Direction`](#direction) - Hinting directions.

---

## skrifa::outline::autohint::outline::Direction

*Enum*

Hinting directions.

The values are such that `dir1 + dir2 == 0` when the directions are
opposite.


**Variants:**
- `None` - Undetermined direction.
- `Right` - Toward the right.
- `Left` - Toward the left.
- `Up` - Toward the top.
- `Down` - Toward the bottom.

**Methods:**

- `fn new(dx: i32, dy: i32) -> Self` - Computes a direction from a vector.
- `fn is_opposite(self: Self, other: Self) -> bool`
- `fn is_same_axis(self: Self, other: Self) -> bool`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



