**font_types > bbox**

# Module: bbox

## Contents

**Structs**

- [`BoundingBox`](#boundingbox) - Minimum and maximum extents of a rectangular region.

---

## font_types::bbox::BoundingBox

*Struct*

Minimum and maximum extents of a rectangular region.

**Generic Parameters:**
- T

**Fields:**
- `x_min: T` - Minimum extent in the x direction-- the left side of a region.
- `y_min: T` - Minimum extent in the y direction. In a Y-up coordinate system,
- `x_max: T` - Maximum extent in the x direction-- the right side of a region.
- `y_max: T` - Maximum extend in the y direction. In a Y-up coordinate system,

**Methods:**

- `fn is_normalized(self: &Self) -> bool` - Return `true` if the bounding box is normalized, i.e. `x_min <= x_max`
- `fn normalize(self: &Self) -> Self` - Return a `BoundingBox` with the min and max values normalized so that
- `fn scale(self: &Self, factor: T) -> Self` - Return a `BoundingBox` scaled by a scale factor of the same type

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



