**skrifa > instance**

# Module: instance

## Contents

**Structs**

- [`Location`](#location) - Ordered sequence of normalized variation coordinates.
- [`LocationRef`](#locationref) - Reference to an ordered sequence of normalized variation coordinates.
- [`Size`](#size) - Font size in pixels per em units.

**Type Aliases**

- [`NormalizedCoord`](#normalizedcoord) - Type for a normalized variation coordinate.

---

## skrifa::instance::Location

*Struct*

Ordered sequence of normalized variation coordinates.

To produce from user coordinates see [`crate::AxisCollection::location`].

This is an owned version of [`LocationRef`]. See the documentation on that
type for more detail.

**Methods:**

- `fn new(len: usize) -> Self` - Creates a new location with the given number of normalized coordinates.
- `fn coords(self: &Self) -> &[NormalizedCoord]` - Returns the underlying slice of normalized coordinates.
- `fn coords_mut(self: & mut Self) -> & mut [NormalizedCoord]` - Returns a mutable reference to the underlying slice of normalized

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::instance::LocationRef

*Struct*

Reference to an ordered sequence of normalized variation coordinates.

To convert from user coordinates see [`crate::AxisCollection::location`].

This type represents a position in the variation space where each
coordinate corresponds to an axis (in the same order as the `fvar` table)
and is a normalized value in the range `[-1..1]`.

See [Coordinate Scales and Normalization](https://learn.microsoft.com/en-us/typography/opentype/spec/otvaroverview#coordinate-scales-and-normalization)
for further details.

If the array is larger in length than the number of axes, extraneous
values are ignored. If it is smaller, unrepresented axes are assumed to be
at their default positions (i.e. 0).

A value of this type constructed with `default()` represents the default
position for each axis.

Normalized coordinates are ignored for non-variable fonts.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn new(coords: &'a [NormalizedCoord]) -> Self` - Creates a new sequence of normalized coordinates from the given array.
- `fn coords(self: &Self) -> &'a [NormalizedCoord]` - Returns the underlying array of normalized coordinates.
- `fn is_default(self: &Self) -> bool` - Returns true if this represents the default location in variation

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **From**
  - `fn from(value: &'a [NormalizedCoord]) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: &'a Location) -> Self`



## skrifa::instance::NormalizedCoord

*Type Alias*: `read_fonts::types::F2Dot14`

Type for a normalized variation coordinate.



## skrifa::instance::Size

*Struct*

Font size in pixels per em units.

Sizes in this crate are represented as a ratio of pixels to the size of
the em square defined by the font. This is equivalent to the `px` unit
in CSS (assuming a DPI scale factor of 1.0).

To retrieve metrics and outlines in font units, use the [unscaled](Self::unscaled)
constructor on this type.

**Tuple Struct**: `()`

**Methods:**

- `fn new(ppem: f32) -> Self` - Creates a new font size from the given value in pixels per em units.
- `fn unscaled() -> Self` - Creates a new font size for generating unscaled metrics or outlines in
- `fn ppem(self: Self) -> Option<f32>` - Returns the raw size in pixels per em units.
- `fn linear_scale(self: Self, units_per_em: u16) -> f32` - Computes a linear scale factor for this font size and the given units

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



