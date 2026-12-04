**zeno > style**

# Module: style

## Contents

**Structs**

- [`Stroke`](#stroke) - Describes the visual style of a stroke.

**Enums**

- [`Cap`](#cap) - Defines the shape to be drawn at the beginning or end of a stroke.
- [`Fill`](#fill) - Describes the visual style of a fill.
- [`Join`](#join) - Defines the connection between two segments of a stroke.
- [`Style`](#style) - Represents the style of a path for rendering or hit testing.

---

## zeno::style::Cap

*Enum*

Defines the shape to be drawn at the beginning or end of a stroke.

**Variants:**
- `Butt` - Flat cap.
- `Square` - Square cap with dimensions equal to half the stroke width.
- `Round` - Rounded cap with radius equal to half the stroke width.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zeno::style::Fill

*Enum*

Describes the visual style of a fill.

**Variants:**
- `NonZero` - The non-zero fill rule.
- `EvenOdd` - The even-odd fill rule.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zeno::style::Join

*Enum*

Defines the connection between two segments of a stroke.

**Variants:**
- `Bevel` - A straight line connecting the segments.
- `Miter` - The segments are extended to their natural intersection point.
- `Round` - An arc between the segments.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zeno::style::Stroke

*Struct*

Describes the visual style of a stroke.

**Generic Parameters:**
- 'a

**Fields:**
- `width: f32` - Width of the stroke.
- `join: Join` - Style for connecting segments of the stroke.
- `miter_limit: f32` - Limit for miter joins.
- `start_cap: Cap` - Style for capping the beginning of an open subpath.
- `end_cap: Cap` - Style for capping the end of an open subpath.
- `dashes: &'a [f32]` - Lengths of dashes in alternating on/off order.
- `offset: f32` - Offset of the first dash.
- `scale: bool` - True if the stroke width should be affected by the scale of a transform.

**Methods:**

- `fn new(width: f32) -> Self` - Creates a new stroke style with the specified width.
- `fn width(self: & mut Self, width: f32) -> & mut Self` - Sets the width of the stroke. The default is 1.
- `fn join(self: & mut Self, join: Join) -> & mut Self` - Sets the join style that determines how individual segments of the path
- `fn miter_limit(self: & mut Self, limit: f32) -> & mut Self` - Sets the limit for miter joins beyond which a bevel will be generated.
- `fn cap(self: & mut Self, cap: Cap) -> & mut Self` - Sets the cap style that will be generated at the start and end of the
- `fn caps(self: & mut Self, start: Cap, end: Cap) -> & mut Self` - Sets both the start and end cap styles for the stroke.
- `fn dash(self: & mut Self, dashes: &'a [f32], offset: f32) -> & mut Self` - Sets the dash array and offset of the stroke. The default is an empty
- `fn scale(self: & mut Self, scale: bool) -> & mut Self` - Sets whether or not scaling is applied to the stroke. The default is true.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zeno::style::Style

*Enum*

Represents the style of a path for rendering or hit testing.

**Generic Parameters:**
- 'a

**Variants:**
- `Fill(Fill)`
- `Stroke(Stroke<'a>)`

**Methods:**

- `fn is_stroke(self: &Self) -> bool` - Returns true if the style is a stroke.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(style: &'a  mut Stroke<'a>) -> Self`
- **From**
  - `fn from(style: &'a Stroke<'a>) -> Self`
- **From**
  - `fn from(style: Stroke<'a>) -> Self`
- **From**
  - `fn from(style: Fill) -> Self`



