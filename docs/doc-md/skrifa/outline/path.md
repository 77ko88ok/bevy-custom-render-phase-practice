**skrifa > outline > path**

# Module: outline::path

## Contents

**Enums**

- [`ToPathError`](#topatherror) - Errors that can occur when converting an outline to a path.

---

## skrifa::outline::path::ToPathError

*Enum*

Errors that can occur when converting an outline to a path.

**Variants:**
- `ContourOrder(usize)` - Contour end point at this index was less than its preceding end point.
- `ExpectedQuad(usize)` - Expected a quadratic off-curve point at this index.
- `ExpectedQuadOrOnCurve(usize)` - Expected a quadratic off-curve or on-curve point at this index.
- `ExpectedCubic(usize)` - Expected a cubic off-curve point at this index.
- `PointFlagMismatch{ num_points: usize, num_flags: usize }` - Expected number of points to == number of flags

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



