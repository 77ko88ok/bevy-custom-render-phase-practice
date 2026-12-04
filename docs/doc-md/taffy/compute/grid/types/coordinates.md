**taffy > compute > grid > types > coordinates**

# Module: compute::grid::types::coordinates

## Contents

**Structs**

- [`GridLine`](#gridline) - Represents a grid line position in "CSS Grid Line" coordinates
- [`OriginZeroLine`](#originzeroline) - Represents a grid line position in "OriginZero" coordinates

**Traits**

- [`GridCoordinate`](#gridcoordinate) - A trait for the different coordinates used to define grid lines.

---

## taffy::compute::grid::types::coordinates::GridCoordinate

*Trait*

A trait for the different coordinates used to define grid lines.



## taffy::compute::grid::types::coordinates::GridLine

*Struct*

Represents a grid line position in "CSS Grid Line" coordinates

"CSS Grid Line" coordinates are those used in grid-row/grid-column in the CSS grid spec:
  - The line at left hand (or top) edge of the explicit grid is line 1
    (and counts up from there)
  - The line at the right hand (or bottom) edge of the explicit grid is -1
    (and counts down from there)
  - 0 is not a valid index

**Tuple Struct**: `()`



## taffy::compute::grid::types::coordinates::OriginZeroLine

*Struct*

Represents a grid line position in "OriginZero" coordinates

"OriginZero" coordinates are a normalized form:
  - The line at left hand (or top) edge of the explicit grid is line 0
  - The next line to the right (or down) is 1, and so on
  - The next line to the left (or up) is -1, and so on

**Tuple Struct**: `(i16)`



