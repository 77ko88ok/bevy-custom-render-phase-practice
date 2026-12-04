**read_fonts > model > pen**

# Module: model::pen

## Contents

**Structs**

- [`ControlBoundsPen`](#controlboundspen) - Pen that generates the control bounds of a glyph outline.
- [`NullPen`](#nullpen) - Pen that drops all drawing output into the ether.
- [`SvgPen`](#svgpen) - Pen that generates SVG style path data.

**Enums**

- [`PathElement`](#pathelement) - Single element of a path.

**Traits**

- [`OutlinePen`](#outlinepen) - Interface for accepting a sequence of path commands.

---

## read_fonts::model::pen::ControlBoundsPen

*Struct*

Pen that generates the control bounds of a glyph outline.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new bounds pen.
- `fn bounding_box(self: &Self) -> Option<BoundingBox<f32>>` - Returns the bounding box collected by this pen.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **OutlinePen**
  - `fn move_to(self: & mut Self, x: f32, y: f32)`
  - `fn line_to(self: & mut Self, x: f32, y: f32)`
  - `fn quad_to(self: & mut Self, cx0: f32, cy0: f32, x: f32, y: f32)`
  - `fn curve_to(self: & mut Self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32)`
  - `fn close(self: & mut Self)`
- **Default**
  - `fn default() -> Self`



## read_fonts::model::pen::NullPen

*Struct*

Pen that drops all drawing output into the ether.

**Unit Struct**

**Trait Implementations:**

- **OutlinePen**
  - `fn move_to(self: & mut Self, _x: f32, _y: f32)`
  - `fn line_to(self: & mut Self, _x: f32, _y: f32)`
  - `fn quad_to(self: & mut Self, _cx0: f32, _cy0: f32, _x: f32, _y: f32)`
  - `fn curve_to(self: & mut Self, _cx0: f32, _cy0: f32, _cx1: f32, _cy1: f32, _x: f32, _y: f32)`
  - `fn close(self: & mut Self)`



## read_fonts::model::pen::OutlinePen

*Trait*

Interface for accepting a sequence of path commands.

**Methods:**

- `move_to`: Emit a command to begin a new subpath at (x, y).
- `line_to`: Emit a line segment from the current point to (x, y).
- `quad_to`: Emit a quadratic bezier segment from the current point with a control
- `curve_to`: Emit a cubic bezier segment from the current point with control
- `close`: Emit a command to close the current subpath.



## read_fonts::model::pen::PathElement

*Enum*

Single element of a path.

**Variants:**
- `MoveTo{ x: f32, y: f32 }` - Begin a new subpath at (x, y).
- `LineTo{ x: f32, y: f32 }` - Draw a line from the current point to (x, y).
- `QuadTo{ cx0: f32, cy0: f32, x: f32, y: f32 }` - Draw a quadratic bezier from the current point with a control point at
- `CurveTo{ cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32 }` - Draw a cubic bezier from the current point with control points at
- `Close` - Close the current subpath.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## read_fonts::model::pen::SvgPen

*Struct*

Pen that generates SVG style path data.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new SVG pen that formats floating point values with the
- `fn with_precision(precision: usize) -> Self` - Creates a new SVG pen with the given precision (the number of digits
- `fn clear(self: & mut Self)` - Clears the content of the internal string.

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **OutlinePen**
  - `fn move_to(self: & mut Self, x: f32, y: f32)`
  - `fn line_to(self: & mut Self, x: f32, y: f32)`
  - `fn quad_to(self: & mut Self, cx0: f32, cy0: f32, x: f32, y: f32)`
  - `fn curve_to(self: & mut Self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32)`
  - `fn close(self: & mut Self)`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: String) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



