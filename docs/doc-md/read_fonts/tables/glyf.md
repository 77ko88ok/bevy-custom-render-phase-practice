**read_fonts > tables > glyf**

# Module: tables::glyf

## Contents

**Modules**

- [`bytecode`](#bytecode) - TrueType hinting bytecode.

**Structs**

- [`Component`](#component) - A reference to another glyph. Part of [CompositeGlyph].
- [`CompositeGlyph`](#compositeglyph) - [CompositeGlyph](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf#glyph-headers)
- [`CompositeGlyphFlags`](#compositeglyphflags) - Flags used in [CompositeGlyph]
- [`CurvePoint`](#curvepoint) - Point with an associated on-curve flag in a simple glyph.
- [`Glyf`](#glyf) - The [glyf (Glyph Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf) table
- [`PointFlags`](#pointflags) - Flags describing the properties of a point.
- [`PointMarker`](#pointmarker) - Marker bits for point flags that are set during variation delta
- [`SimpleGlyph`](#simpleglyph) - The [Glyph Header](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf#glyph-headers)
- [`SimpleGlyphFlags`](#simpleglyphflags) - Flags used in [SimpleGlyph]
- [`Transform`](#transform) - Transform for a composite component.

**Enums**

- [`Anchor`](#anchor) - Anchor position for a composite component.
- [`Glyph`](#glyph) - Simple or composite glyph.

**Traits**

- [`PointCoord`](#pointcoord) - Trait for types that are usable for TrueType point coordinates.

---

## read_fonts::tables::glyf::Anchor

*Enum*

Anchor position for a composite component.

**Variants:**
- `Offset{ x: i16, y: i16 }`
- `Point{ base: u16, component: u16 }`

**Methods:**

- `fn compute_flags(self: &Self) -> CompositeGlyphFlags` - Compute the flags that describe this anchor

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::tables::glyf::Component

*Struct*

A reference to another glyph. Part of [CompositeGlyph].

**Fields:**
- `flags: CompositeGlyphFlags` - Component flags.
- `glyph: GlyphId16` - Glyph identifier.
- `anchor: Anchor` - Anchor for component placement.
- `transform: Transform` - Component transformation matrix.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::tables::glyf::CompositeGlyph

*Struct*

[CompositeGlyph](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf#glyph-headers)

**Generic Parameters:**
- 'a

**Methods:**

- `fn components(self: &Self) -> impl Trait` - Returns an iterator over the components of the composite glyph.
- `fn component_glyphs_and_flags(self: &Self) -> impl Trait` - Returns an iterator that yields the glyph identifier and flags of each
- `fn count_and_instructions(self: &Self) -> (usize, Option<&'a [u8]>)` - Returns the component count and TrueType interpreter instructions
- `fn instructions(self: &Self) -> Option<&'a [u8]>` - Returns the TrueType interpreter instructions.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn number_of_contours(self: &Self) -> i16` - If the number of contours is greater than or equal to zero,
- `fn x_min(self: &Self) -> i16` - Minimum x for coordinate data.
- `fn y_min(self: &Self) -> i16` - Minimum y for coordinate data.
- `fn x_max(self: &Self) -> i16` - Maximum x for coordinate data.
- `fn y_max(self: &Self) -> i16` - Maximum y for coordinate data.
- `fn component_data(self: &Self) -> &'a [u8]` - component flag
- `fn number_of_contours_byte_range(self: &Self) -> Range<usize>`
- `fn x_min_byte_range(self: &Self) -> Range<usize>`
- `fn y_min_byte_range(self: &Self) -> Range<usize>`
- `fn x_max_byte_range(self: &Self) -> Range<usize>`
- `fn y_max_byte_range(self: &Self) -> Range<usize>`
- `fn component_data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::glyf::CompositeGlyphFlags

*Struct*

Flags used in [CompositeGlyph]

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u16` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u16) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u16) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** Copy, Eq, Zeroable, AnyBitPattern

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOr**
  - `fn bitor(self: Self, other: CompositeGlyphFlags) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## read_fonts::tables::glyf::CurvePoint

*Struct*

Point with an associated on-curve flag in a simple glyph.

This type is a simpler representation of the data in the blob.

**Fields:**
- `x: i16` - X coordinate.
- `y: i16` - Y coordinate.
- `on_curve: bool` - True if this is an on-curve point.

**Methods:**

- `fn new(x: i16, y: i16, on_curve: bool) -> Self` - Construct a new `CurvePoint`
- `fn on_curve(x: i16, y: i16) -> Self` - Convenience method to construct an on-curve point
- `fn off_curve(x: i16, y: i16) -> Self` - Convenience method to construct an off-curve point

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::tables::glyf::Glyf

*Struct*

The [glyf (Glyph Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::glyf::Glyph

*Enum*

Simple or composite glyph.

**Generic Parameters:**
- 'a

**Variants:**
- `Simple(SimpleGlyph<'a>)`
- `Composite(CompositeGlyph<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn number_of_contours(self: &Self) -> i16` - If the number of contours is greater than or equal to zero,
- `fn x_min(self: &Self) -> i16` - Minimum x for coordinate data.
- `fn y_min(self: &Self) -> i16` - Minimum y for coordinate data.
- `fn x_max(self: &Self) -> i16` - Maximum x for coordinate data.
- `fn y_max(self: &Self) -> i16` - Maximum y for coordinate data.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::glyf::PointCoord

*Trait*

Trait for types that are usable for TrueType point coordinates.

**Methods:**

- `from_fixed`
- `from_i32`
- `to_f32`
- `midpoint`



## read_fonts::tables::glyf::PointFlags

*Struct*

Flags describing the properties of a point.

Some properties, such as on- and off-curve flags are intrinsic to the point
itself. Others, designated as markers are set and cleared while an outline
is being transformed during variation application and hinting.

**Tuple Struct**: `()`

**Methods:**

- `fn on_curve() -> Self` - Creates a new on curve point flag.
- `fn off_curve_quad() -> Self` - Creates a new off curve quadratic point flag.
- `fn off_curve_cubic() -> Self` - Creates a new off curve cubic point flag.
- `fn from_bits(bits: u8) -> Self` - Creates a point flag from the given bits. These are truncated
- `fn is_on_curve(self: Self) -> bool` - Returns true if this is an on curve point.
- `fn is_off_curve_quad(self: Self) -> bool` - Returns true if this is an off curve quadratic point.
- `fn is_off_curve_cubic(self: Self) -> bool` - Returns true if this is an off curve cubic point.
- `fn is_off_curve(self: Self) -> bool`
- `fn flip_on_curve(self: & mut Self)` - Flips the state of the on curve flag.
- `fn set_on_curve(self: & mut Self)` - Enables the on curve flag.
- `fn clear_on_curve(self: & mut Self)` - Disables the on curve flag.
- `fn has_marker(self: Self, marker: PointMarker) -> bool` - Returns true if the given marker is set for this point.
- `fn set_marker(self: & mut Self, marker: PointMarker)` - Applies the given marker to this point.
- `fn clear_marker(self: & mut Self, marker: PointMarker)` - Clears the given marker for this point.
- `fn without_markers(self: Self) -> Self` - Returns a copy with all markers cleared.
- `fn to_bits(self: Self) -> u8` - Returns the underlying bits.

**Traits:** AnyBitPattern, NoUninit, Copy, Eq, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::glyf::PointMarker

*Struct*

Marker bits for point flags that are set during variation delta
processing and hinting.

**Tuple Struct**: `()`

**Methods:**


**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::glyf::SimpleGlyph

*Struct*

The [Glyph Header](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf#glyph-headers)

**Generic Parameters:**
- 'a

**Methods:**

- `fn num_points(self: &Self) -> usize` - Returns the total number of points.
- `fn has_overlapping_contours(self: &Self) -> bool` - Returns true if the contours in the simple glyph may overlap.
- `fn read_points_fast<C>(self: &Self, points: & mut [Point<C>], flags: & mut [PointFlags]) -> Result<(), ReadError>` - Reads points and flags into the provided buffers.
- `fn points(self: &Self) -> impl Trait` - Returns an iterator over the points in the glyph.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn number_of_contours(self: &Self) -> i16` - If the number of contours is greater than or equal to zero,
- `fn x_min(self: &Self) -> i16` - Minimum x for coordinate data.
- `fn y_min(self: &Self) -> i16` - Minimum y for coordinate data.
- `fn x_max(self: &Self) -> i16` - Maximum x for coordinate data.
- `fn y_max(self: &Self) -> i16` - Maximum y for coordinate data.
- `fn end_pts_of_contours(self: &Self) -> &'a [BigEndian<u16>]` - Array of point indices for the last point of each contour,
- `fn instruction_length(self: &Self) -> u16` - Total number of bytes for instructions. If instructionLength is
- `fn instructions(self: &Self) -> &'a [u8]` - Array of instruction byte code for the glyph.
- `fn glyph_data(self: &Self) -> &'a [u8]` - the raw data for flags & x/y coordinates
- `fn number_of_contours_byte_range(self: &Self) -> Range<usize>`
- `fn x_min_byte_range(self: &Self) -> Range<usize>`
- `fn y_min_byte_range(self: &Self) -> Range<usize>`
- `fn x_max_byte_range(self: &Self) -> Range<usize>`
- `fn y_max_byte_range(self: &Self) -> Range<usize>`
- `fn end_pts_of_contours_byte_range(self: &Self) -> Range<usize>`
- `fn instruction_length_byte_range(self: &Self) -> Range<usize>`
- `fn instructions_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::glyf::SimpleGlyphFlags

*Struct*

Flags used in [SimpleGlyph]

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u8` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u8) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** Copy, Eq, Zeroable, AnyBitPattern

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOr**
  - `fn bitor(self: Self, other: SimpleGlyphFlags) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## read_fonts::tables::glyf::Transform

*Struct*

Transform for a composite component.

**Fields:**
- `xx: F2Dot14` - X scale factor.
- `yx: F2Dot14` - YX skew factor.
- `xy: F2Dot14` - XY skew factor.
- `yy: F2Dot14` - Y scale factor.

**Methods:**

- `fn compute_flags(self: &Self) -> CompositeGlyphFlags` - Compute the flags that describe this transform

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## Module: bytecode

TrueType hinting bytecode.



