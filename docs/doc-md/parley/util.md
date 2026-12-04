**parley > util**

# Module: util

## Contents

**Structs**

- [`BoundingBox`](#boundingbox) - A bounding box.

---

## parley::util::BoundingBox

*Struct*

A bounding box.

**Fields:**
- `x0: f64` - The left edge.
- `y0: f64` - The top edge.
- `x1: f64` - The right edge.
- `y1: f64` - The bottom edge.

**Methods:**

- `fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self` - A new bounding box from minimum and maximum coordinates.
- `fn width(self: &Self) -> f64` - The width of the bounding box.
- `fn height(self: &Self) -> f64` - The height of the bounding box.
- `fn union(self: &Self, other: Self) -> Self` - The smallest bounding box enclosing two bounding boxes.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



